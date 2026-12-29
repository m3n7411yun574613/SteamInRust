//! COMMS — first UI prototype for the BLACKSITE communications area.
//!
//! This deliberately ships as a UI-only prototype. It does not connect to
//! Discord, capture a microphone, or transmit voice. A real voice transport
//! must be implemented only after protocol, policy and license review.

use extensions::{Ctx, Extension, Manifest, PageSpec};
use ui::icons;

const ROOMS: &[&str] = &["General", "Ranked", "Chill", "AFK"];

#[derive(Default)]
pub struct Comms {
    selected_room: usize,
}

impl Extension for Comms {
    fn manifest(&self) -> Manifest {
        Manifest {
            id: "comms",
            name: "COMMS",
            author: "BLACKSITE",
            description: "BLACKSITE communications UI prototype",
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
        let theme = ctx.theme;
        let selected = self.selected_room.min(ROOMS.len() - 1);
        self.selected_room = selected;

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(theme.spacing.lg);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("COMMS").size(25.0).strong().color(theme.text));
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new("COMMUNICATIONS")
                            .size(10.0)
                            .strong()
                            .color(theme.text_faint),
                    );
                });
                ui.add_space(theme.spacing.xs);
                ui.label(
                    egui::RichText::new("Voice spaces and conversations")
                        .size(13.0)
                        .color(theme.text_dim),
                );
                ui.add_space(theme.spacing.md);

                ui.horizontal(|ui| {
                    // Space / channel navigation, visually close to the
                    // compact left rail used by desktop voice clients.
                    ui.vertical(|ui| {
                        ui.set_width(205.0);
                        ui.group(|ui| {
                            ui.set_width(185.0);
                            ui.label(egui::RichText::new("SPACES").size(10.0).strong().color(theme.text_faint));
                            ui.add_space(8.0);
                            ui.label(egui::RichText::new("BLACKSITE").strong().color(theme.text));
                            ui.separator();
                            ui.label(egui::RichText::new("VOICE CHANNELS").size(10.0).strong().color(theme.text_faint));
                            for (index, room) in ROOMS.iter().enumerate() {
                                let label = if index == selected { format!("●  {room}") } else { format!("   {room}") };
                                if ui.selectable_label(index == selected, label).clicked() {
                                    self.selected_room = index;
                                }
                            }
                            ui.add_space(12.0);
                            ui.label(egui::RichText::new("TEXT CHANNELS").size(10.0).strong().color(theme.text_faint));
                            ui.label(egui::RichText::new("#  general").color(theme.text_dim));
                            ui.label(egui::RichText::new("#  clips").color(theme.text_dim));
                        });
                    });

                    ui.add_space(theme.spacing.sm);

                    // Main voice room.
                    ui.vertical(|ui| {
                        ui.set_min_width(390.0);
                        ui.set_max_width(760.0);
                        ui.group(|ui| {
                            ui.set_min_width(370.0);
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(ROOMS[selected]).size(19.0).strong().color(theme.text));
                                ui.label(egui::RichText::new("VOICE").size(10.0).strong().color(theme.text_faint));
                            });
                            ui.add_space(5.0);
                            ui.label(egui::RichText::new("A quiet place to talk and play together.").color(theme.text_dim));
                            ui.add_space(24.0);
                            ui.vertical_centered(|ui| {
                                ui.add_space(18.0);
                                ui.label(egui::RichText::new("◉").size(42.0).color(theme.text_faint));
                                ui.add_space(8.0);
                                ui.label(egui::RichText::new("No one is connected").size(17.0).strong().color(theme.text));
                                ui.label(egui::RichText::new("Join this voice space to talk with your friends.").color(theme.text_dim));
                                ui.add_space(18.0);
                                ui.add_enabled(false, egui::Button::new("Connect to voice"));
                                ui.add_space(12.0);
                                ui.label(
                                    egui::RichText::new("VOICE TRANSPORT NOT CONNECTED")
                                        .size(9.0)
                                        .strong()
                                        .color(theme.away),
                                );
                                ui.add_space(12.0);
                            });
                        });

                        ui.add_space(theme.spacing.md);
                        ui.group(|ui| {
                            ui.label(egui::RichText::new("VOICE CONTROLS").size(10.0).strong().color(theme.text_faint));
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.add_enabled(false, egui::Button::new("Microphone"));
                                ui.add_enabled(false, egui::Button::new("Deafen"));
                                ui.add_enabled(false, egui::Button::new("Settings"));
                            });
                            ui.add_space(5.0);
                            ui.label(
                                egui::RichText::new("Audio devices, noise suppression and voice controls will appear here.")
                                    .size(11.0)
                                    .color(theme.text_dim),
                            );
                        });
                    });

                    ui.add_space(theme.spacing.sm);

                    // Member list and prototype status.
                    ui.vertical(|ui| {
                        ui.set_width(175.0);
                        ui.group(|ui| {
                            ui.set_width(155.0);
                            ui.label(egui::RichText::new("IN THIS ROOM").size(10.0).strong().color(theme.text_faint));
                            ui.add_space(12.0);
                            ui.label(egui::RichText::new("Nobody here yet").color(theme.text_dim));
                            ui.add_space(18.0);
                            ui.separator();
                            ui.label(egui::RichText::new("BUILD STATUS").size(10.0).strong().color(theme.text_faint));
                            ui.label(egui::RichText::new("UI prototype").color(theme.text));
                            ui.label(egui::RichText::new("Voice backend pending").size(10.0).color(theme.away));
                        });
                    });
                });
            });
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
