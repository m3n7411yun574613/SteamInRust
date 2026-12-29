//! COMMS — Steam group text channels and native Steam voice rooms.
//!
//! COMMS uses the same group-chat, message-history and voice commands as
//! Friends & Chat. It does not invent rooms or run a second audio transport.

use client::{ChatTarget, Command};
use egui::{Align, Layout, Ui};
use extensions::{Ctx, Extension, Manifest, PageSpec};
use i18n::t;
use model::{
    ChatGroup, ChatRoom,
    voice::{Call, CallPhase, CallTarget, Participant, VoiceOp},
};
use std::collections::{HashMap, HashSet};
use ui::{Theme, icons, widgets as w};

/// A room selection that always points at a real room supplied by Steam.
fn preferred_room(group: &ChatGroup) -> Option<u64> {
    if group.default_room != 0 && group.rooms.iter().any(|room| room.id == group.default_room) {
        return Some(group.default_room);
    }
    group
        .rooms
        .iter()
        .find(|room| room.voice)
        .or_else(|| group.rooms.first())
        .map(|room| room.id)
}

/// The name Steam shows for a group, including unnamed group chats of friends.
fn group_name(state: &client::State, group: &ChatGroup) -> String {
    if !group.name.trim().is_empty() {
        return group.name.trim().to_owned();
    }
    let names: Vec<String> = state
        .chat_group_members
        .get(&group.id)
        .map(|members| {
            members
                .iter()
                .filter(|id| **id != state.steam_id)
                .map(|id| state.persona(*id).display_name())
                .filter(|name| !name.is_empty())
                .take(4)
                .collect()
        })
        .unwrap_or_default();
    if names.is_empty() {
        t!("Group chat").to_string()
    } else {
        names.join(", ")
    }
}

fn room_name(room: &ChatRoom) -> String {
    if room.name.trim().is_empty() {
        t!("general").to_string()
    } else {
        room.name.trim().to_owned()
    }
}

/// Adapt the shared chat renderer to the same command path as the main Friends UI.
struct CommsSender<'a, 'b>(&'a Ctx<'b>);

impl super::chat::Sender for CommsSender<'_, '_> {
    fn send(&self, command: Command) {
        self.0.send(command);
    }
}

#[derive(Default)]
pub struct Comms {
    selected_group: Option<u64>,
    selected_room: Option<u64>,
    input: String,
    groups_asked: bool,
    history_asked: HashSet<(u64, u64)>,
    acked: HashMap<(u64, u64), u32>,
}

impl Extension for Comms {
    fn manifest(&self) -> Manifest {
        Manifest {
            id: "comms",
            name: "COMMS",
            author: "BLACKSITE",
            description: "Steam group conversations and voice channels",
            core: true,
            ..Manifest::DEFAULT
        }
    }

    fn pages(&self) -> Vec<PageSpec> {
        vec![PageSpec::new("comms", "COMMS", icons::CHATS).main().order(30)]
    }

    fn page_bar(&mut self, _page: &str, ui: &mut egui::Ui, ctx: &mut Ctx) -> bool {
        ui.label(egui::RichText::new("BLACKSITE").strong().color(ctx.theme.text_dim));
        ui.label(egui::RichText::new("/").color(ctx.theme.text_faint));
        ui.label(egui::RichText::new("COMMS").strong().color(ctx.theme.text));
        true
    }

    fn page(&mut self, _page: &str, ui: &mut egui::Ui, ctx: &mut Ctx) {
        if ctx.state.chat_groups.is_none() && !self.groups_asked {
            self.groups_asked = true;
            ctx.send(Command::LoadChatGroups);
        }

        // Own the result so the UI can send commands without holding a borrow
        // into State across the entire page.
        let groups_result = ctx.state.chat_groups.clone();
        let theme = ctx.theme;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(theme.spacing.lg);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("COMMS").size(25.0).strong().color(theme.text));
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new("STEAM GROUPS")
                            .size(10.0)
                            .strong()
                            .color(theme.text_faint),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if w::icon_button(ui, theme, icons::REFRESH, t!("Refresh groups"), false, 0).clicked() {
                            self.groups_asked = true;
                            ctx.send(Command::LoadChatGroups);
                        }
                    });
                });
                ui.add_space(theme.spacing.xs);
                ui.label(
                    egui::RichText::new(t!("Real group chats, text channels and Steam voice rooms"))
                        .size(13.0)
                        .color(theme.text_dim),
                );
                ui.add_space(theme.spacing.md);

                match groups_result {
                    None => {
                        w::loading(ui, theme, t!("Loading Steam groups…"));
                    }
                    Some(Err(error)) => {
                        ui.group(|ui| {
                            ui.label(egui::RichText::new(t!("Could not load group chats")).strong().color(theme.text));
                            ui.label(egui::RichText::new(error).color(theme.danger));
                            if w::button(ui, theme, Some(icons::REFRESH), t!("Try again"), w::Kind::Secondary, w::Size::Sm).clicked() {
                                self.groups_asked = true;
                                ctx.send(Command::LoadChatGroups);
                            }
                        });
                    }
                    Some(Ok(groups)) if groups.is_empty() => {
                        ui.group(|ui| {
                            ui.label(egui::RichText::new(t!("No Steam group chats yet")).strong().color(theme.text));
                            ui.label(
                                egui::RichText::new(t!("Steam group chats you belong to will appear here with their real channels and members."))
                                    .color(theme.text_dim),
                            );
                        });
                    }
                    Some(Ok(groups)) => self.show_groups(ui, theme, ctx, &groups),
                }
            });
    }
}

impl Comms {
    fn show_groups(&mut self, ui: &mut Ui, theme: &Theme, ctx: &mut Ctx, groups: &[ChatGroup]) {
        let selected_group = self
            .selected_group
            .filter(|id| groups.iter().any(|group| group.id == *id))
            .or_else(|| groups.first().map(|group| group.id));
        if self.selected_group != selected_group {
            self.selected_group = selected_group;
            self.selected_room = selected_group
                .and_then(|id| groups.iter().find(|group| group.id == id))
                .and_then(preferred_room);
        }

        let active_group = selected_group.and_then(|id| groups.iter().find(|group| group.id == id)).cloned();
        let room_id = active_group.as_ref().and_then(|group| {
            self.selected_room
                .filter(|id| group.rooms.iter().any(|room| room.id == *id))
                .or_else(|| preferred_room(group))
        });
        if self.selected_room != room_id {
            self.selected_room = room_id;
        }

        ui.horizontal_top(|ui| {
            let sidebar_width = theme.dense(215.0).min((ui.available_width() * 0.34).max(theme.dense(170.0)));
            ui.allocate_ui_with_layout(
                egui::vec2(sidebar_width, ui.available_height()),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.group(|ui| {
                        ui.set_width(sidebar_width - theme.spacing.md);
                        ui.label(w::body_s(theme, t!("GROUP CHATS"), theme.text_faint));
                        ui.add_space(theme.spacing.xs);
                        for group in groups {
                            let name = group_name(ctx.state, group);
                            let count = group.active_members;
                            let label = if count > 0 { format!("{name}  ·  {count}") } else { name };
                            if ui.selectable_label(self.selected_group == Some(group.id), label).clicked() {
                                self.selected_group = Some(group.id);
                                self.selected_room = preferred_room(group);
                            }
                        }
                    });
                    ui.add_space(theme.spacing.sm);
                    if let Some(group) = active_group.as_ref() {
                        ui.group(|ui| {
                            ui.set_width(sidebar_width - theme.spacing.md);
                            ui.label(w::body_s(theme, t!("CHANNELS"), theme.text_faint));
                            ui.add_space(theme.spacing.xs);
                            for room in &group.rooms {
                                let name = room_name(room);
                                let label = if room.voice {
                                    let count = room.in_voice.len();
                                    if count > 0 {
                                        format!("{}  {name}  ({count})", icons::MICROPHONE)
                                    } else {
                                        format!("{}  {name}", icons::MICROPHONE)
                                    }
                                } else {
                                    format!("#  {name}")
                                };
                                let response = ui.selectable_label(self.selected_room == Some(room.id), label);
                                if response.clicked() {
                                    self.selected_room = Some(room.id);
                                }
                                if room.voice {
                                    let names: Vec<String> = room
                                        .in_voice
                                        .iter()
                                        .map(|id| ctx.state.persona(*id).display_name())
                                        .filter(|name| !name.is_empty())
                                        .collect();
                                    if !names.is_empty() {
                                        response.on_hover_text(t!("In voice: {names}", names = names.join(", ")));
                                    }
                                }
                            }
                            if group.rooms.is_empty() {
                                ui.label(w::body_s(theme, t!("This group has no channels."), theme.text_dim));
                            }
                        });
                    }
                },
            );

            ui.add_space(theme.spacing.sm);
            ui.vertical(|ui| {
                ui.set_min_width(theme.dense(360.0));
                if let Some(group) = active_group {
                    let name = group_name(ctx.state, &group);
                    if let Some(room) = room_id.and_then(|id| group.rooms.iter().find(|room| room.id == id)).cloned() {
                        ui.horizontal(|ui| {
                            ui.label(w::heading_s(theme, &room_name(&room), theme.text));
                            ui.label(w::body_s(
                                theme,
                                if room.voice { t!("VOICE") } else { t!("TEXT") },
                                theme.text_faint,
                            ));
                        });
                        ui.label(w::body_s(theme, name, theme.text_dim));
                        ui.add_space(theme.spacing.sm);
                        if room.voice {
                            self.voice_room(ui, theme, ctx, &group, &room);
                        } else {
                            self.text_room(ui, theme, ctx, &group, &room);
                        }
                    } else {
                        ui.group(|ui| {
                            ui.label(w::heading_s(theme, &name, theme.text));
                            ui.label(w::body_m(theme, t!("No channels are available in this group."), theme.text_dim));
                        });
                    }
                } else {
                    ui.label(w::body_m(theme, t!("Choose a Steam group chat."), theme.text_dim));
                }
            });
        });
    }

    fn text_room(&mut self, ui: &mut Ui, theme: &Theme, ctx: &mut Ctx, group: &ChatGroup, room: &ChatRoom) {
        let key = (group.id, room.id);
        if self.history_asked.insert(key) {
            ctx.send(Command::LoadGroupHistory { group: group.id, room: room.id, before: None });
        }

        let messages = ctx.state.group_messages.get(&key).cloned().unwrap_or_default();
        if let Some(last) = messages.last().map(|message| message.time) {
            if self.acked.get(&key) != Some(&last) {
                self.acked.insert(key, last);
                ctx.send(Command::AckGroupRoom { group: group.id, room: room.id, time: last });
            }
        }

        let shown: Vec<super::chat::Msg> = messages.iter().map(super::chat::Msg::group).collect();
        let loading = !(self.history_asked.contains(&key) && ctx.state.group_more.contains_key(&key));
        let more = ctx.state.group_more.get(&key) == Some(&true);
        let mut older = false;
        let height = ui.available_height();
        let sender = CommsSender(ctx);
        let env = super::chat::Env {
            state: ctx.state,
            client: &sender,
            steam_root: Some(&ctx.local.steam_root),
            language: i18n::language().steam_name().to_string(),
        };
        let actions = super::chat::conversation(
            ui,
            theme,
            &env,
            ChatTarget::Group { group: group.id, room: room.id },
            &shown,
            &mut self.input,
            height,
            more.then_some(&mut older),
            loading,
        );
        drop(env);
        drop(sender);

        if older {
            if let Some(first) = messages.first() {
                ctx.send(Command::LoadGroupHistory {
                    group: group.id,
                    room: room.id,
                    before: Some((first.time, first.ordinal)),
                });
            }
        }
        for action in actions {
            ctx.act(action);
        }
    }

    fn voice_room(&mut self, ui: &mut Ui, theme: &Theme, ctx: &mut Ctx, group: &ChatGroup, room: &ChatRoom) {
        let target = CallTarget::Room { group: group.id, room: room.id };
        match ctx.state.voice.call.clone() {
            Some(call) if call.target == target => self.active_call(ui, theme, ctx, &call),
            Some(_) => {
                ui.group(|ui| {
                    ui.label(w::heading_s(theme, t!("Another voice call is active"), theme.text));
                    ui.label(
                        w::body_m(
                            theme,
                            t!("Leave the current call before joining this room. Nothing will be switched automatically."),
                            theme.text_dim,
                        ),
                    );
                    if w::button(ui, theme, Some(icons::PHONE_DISCONNECT), t!("Leave current call"), w::Kind::Danger, w::Size::Sm).clicked() {
                        ctx.send(Command::Voice(VoiceOp::Leave));
                    }
                });
            }
            None => {
                ui.group(|ui| {
                    ui.label(w::heading_s(theme, t!("Steam voice room"), theme.text));
                    ui.label(w::body_m(theme, t!("Join this room using your Steam voice connection."), theme.text_dim));
                    ui.horizontal(|ui| {
                        if w::button(ui, theme, Some(icons::MICROPHONE), t!("Join voice"), w::Kind::Primary, w::Size::Md).clicked() {
                            ctx.send(Command::Voice(VoiceOp::JoinRoom { group: group.id, room: room.id }));
                        }
                        if w::icon_button(ui, theme, icons::GEAR, t!("Voice settings"), false, 0).clicked() {
                            ctx.navigate("settings", Some("voice".into()));
                        }
                    });
                });
            }
        }

        if ctx.state.voice.call.as_ref().is_none_or(|call| call.target != target) {
            self.room_roster(ui, theme, ctx, room);
        }
    }

    fn active_call(&mut self, ui: &mut Ui, theme: &Theme, ctx: &mut Ctx, call: &Call) {
        let phase = match call.phase {
            CallPhase::Connecting => t!("Connecting"),
            CallPhase::Ringing => t!("Ringing"),
            CallPhase::InCall => t!("Connected"),
        };
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(icons::MICROPHONE).color(if call.phase == CallPhase::InCall { theme.online } else { theme.away }));
                ui.vertical(|ui| {
                    ui.label(w::heading_s(theme, t!("In voice"), theme.text));
                    ui.label(w::body_s(theme, phase, theme.text_dim));
                });
            });
            if call.people.iter().any(|person| person.talking) {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
            }
            if let Some(problem) = &call.mic_problem {
                ui.label(egui::RichText::new(t!("No microphone: others cannot hear you")).color(theme.danger)).on_hover_text(problem);
            }
            if let Some(problem) = &call.speaker_problem {
                ui.label(egui::RichText::new(t!("No speakers: you cannot hear others")).color(theme.danger)).on_hover_text(problem);
            }

            ui.add_space(theme.spacing.sm);
            ui.label(w::body_s(theme, t!("PARTICIPANTS"), theme.text_faint));
            if call.people.is_empty() {
                ui.label(w::body_m(theme, t!("Waiting for participants…"), theme.text_dim));
            } else {
                for person in &call.people {
                    self.participant_row(ui, theme, ctx, person, call);
                }
            }
            ui.add_space(theme.spacing.sm);
            ui.horizontal(|ui| {
                let (mic_icon, mic_label) = if call.muted {
                    (icons::MICROPHONE_SLASH, t!("Unmute"))
                } else {
                    (icons::MICROPHONE, t!("Mute"))
                };
                if w::button(ui, theme, Some(mic_icon), mic_label, w::Kind::Secondary, w::Size::Sm).clicked() {
                    ctx.send(Command::Voice(VoiceOp::SetMuted(!call.muted)));
                }
                let (sound_icon, sound_label) = if call.deaf {
                    (icons::SPEAKER_HIGH, t!("Turn sound on"))
                } else {
                    (icons::SPEAKER_SLASH, t!("Deafen"))
                };
                if w::button(ui, theme, Some(sound_icon), sound_label, w::Kind::Secondary, w::Size::Sm).clicked() {
                    ctx.send(Command::Voice(VoiceOp::SetDeaf(!call.deaf)));
                }
                if w::icon_button(ui, theme, icons::GEAR, t!("Voice settings"), false, 0).clicked() {
                    ctx.navigate("settings", Some("voice".into()));
                }
                if w::button(ui, theme, Some(icons::PHONE_DISCONNECT), t!("Leave voice"), w::Kind::Danger, w::Size::Sm).clicked() {
                    ctx.send(Command::Voice(VoiceOp::Leave));
                }
            });
            if ctx.state.voice_settings.push_to_talk {
                ui.label(w::body_s(theme, t!("Push to talk is enabled in Voice settings."), theme.text_dim));
            }
        });
    }

    fn participant_row(&mut self, ui: &mut Ui, theme: &Theme, ctx: &mut Ctx, person: &Participant, call: &Call) {
        let local = person.steam_id == ctx.state.steam_id;
        let persona = ctx.state.persona(person.steam_id);
        let name = if local { t!("You").to_string() } else { persona.display_name() };
        let (muted, deaf) = if local {
            (call.muted, call.deaf)
        } else {
            (person.muted || person.no_mic, person.deaf)
        };
        let status = if deaf {
            t!("Sound off").to_string()
        } else if muted {
            t!("Muted").to_string()
        } else if person.talking {
            t!("Talking").to_string()
        } else {
            t!("Connected").to_string()
        };
        let status_color = if muted || deaf {
            theme.danger
        } else if person.talking {
            theme.online
        } else {
            theme.text_dim
        };
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(if person.talking { "●" } else { "○" }).color(if person.talking { theme.online } else { theme.text_faint }));
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(w::body_m(theme, name, theme.text));
                ui.label(w::body_s(theme, status, status_color));
            });
            if !local {
                let mut volume = ctx.state.voice_settings.volume_of(person.steam_id);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(egui::Slider::new(&mut volume, 0.0..=4.0).show_value(false).text(t!("Volume"))).changed() {
                        ctx.send(Command::Voice(VoiceOp::SetPersonVolume(person.steam_id, volume)));
                    }
                });
            }
        });
    }

    fn room_roster(&mut self, ui: &mut Ui, theme: &Theme, ctx: &mut Ctx, room: &ChatRoom) {
        ui.add_space(theme.spacing.md);
        ui.label(w::body_s(theme, t!("IN THIS ROOM"), theme.text_faint));
        if room.in_voice.is_empty() {
            ui.label(w::body_m(theme, t!("Nobody is connected to this voice room."), theme.text_dim));
            return;
        }
        for id in &room.in_voice {
            let persona = ctx.state.persona(*id);
            let name = if *id == ctx.state.steam_id { t!("You").to_string() } else { persona.display_name() };
            ui.label(w::body_m(theme, name, theme.text));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room(id: u64, voice: bool) -> model::ChatRoom {
        model::ChatRoom { id, voice, ..Default::default() }
    }

    fn group(default_room: u64, rooms: Vec<model::ChatRoom>) -> model::ChatGroup {
        model::ChatGroup { default_room, rooms, ..Default::default() }
    }

    #[test]
    fn keeps_a_valid_default_room_even_when_another_voice_room_exists() {
        let group = group(20, vec![room(10, true), room(20, false)]);
        assert_eq!(preferred_room(&group), Some(20));
    }

    #[test]
    fn falls_back_to_the_first_voice_room_when_default_is_missing() {
        let group = group(99, vec![room(10, false), room(20, true), room(30, true)]);
        assert_eq!(preferred_room(&group), Some(20));
    }

    #[test]
    fn falls_back_to_the_first_room_when_no_voice_room_exists() {
        let group = group(99, vec![room(10, false), room(20, false)]);
        assert_eq!(preferred_room(&group), Some(10));
    }

    #[test]
    fn returns_none_when_group_has_no_rooms() {
        let group = group(0, Vec::new());
        assert_eq!(preferred_room(&group), None);
    }
}
