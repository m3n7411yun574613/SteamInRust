//! Built-in extensions. Every page in the app lives here and uses the same
//! public API as third-party extensions. To add your own, write a type that
//! implements `extensions::Extension` and register it below. For scripts that
//! users install themselves, see the `plugins` crate.

mod broadcast;
pub mod community_home;
pub mod friends;
pub mod chat;
mod comms;
pub(crate) mod downloads;
pub(crate) mod emoticons;
mod gallery;
pub mod hub;
mod idle;
pub mod operations;
pub(crate) mod inventory;
pub mod library;
pub(crate) mod plugins;
mod support;
pub(crate) mod profile;
pub mod screenshots;
pub mod settings;
mod settings_account;
mod settings_family;
pub mod store;
mod workshop;

use extensions::Registry;

pub fn registry(rt: tokio::runtime::Handle, ctx: egui::Context, flags: settings::SharedFlags) -> Registry {
    let mut r = Registry::default();
    r.register(store::Store::new(rt.clone(), ctx.clone()));
    r.register(library::Library::new(rt.clone(), ctx.clone(), flags.clone()));
    r.register(community_home::CommunityHome::default());
    chat::init(rt.clone(), ctx.clone());
    r.register(friends::Friends::default());
    r.register(comms::Comms::default());
    profile::set_runtime(rt.clone());
    r.register(profile::Profile::default());
    r.register(downloads::Downloads::new(flags.clone()));
    r.register(workshop::Workshop::default());
    r.register(hub::Hub::new(rt.clone(), ctx.clone()));
    r.register(broadcast::Broadcast::new(rt.clone(), ctx.clone()));
    r.register(inventory::Inventory::default());
    r.register(support::Support::default());
    r.register(screenshots::Screenshots::default());
    r.register(plugins::Plugins::new(rt.clone(), ctx.clone()));
    r.register(idle::Idle::default());
    r.register(operations::Operations::default());
    r.register(settings::Settings::new(flags));
    // The design gallery, only when asked for (`--page=gallery`).
    if std::env::args().any(|a| a == "--page=gallery") {
        r.register(gallery::Gallery::default());
    }
    r
}

/// One row of the library: owned and/or installed.
#[derive(Clone, Copy)]
pub struct Entry<'a> {
    pub app_id: model::AppId,
    pub name: &'a str,
    pub installed: Option<&'a model::InstalledGame>,
    pub owned: Option<&'a model::OwnedApp>,
}

/// Merge owned apps (from Steam) with games found on disk.
pub fn entries<'a>(state: &'a client::State, local: &'a local::LocalState) -> Vec<Entry<'a>> {
    let mut installed: std::collections::HashMap<_, _> = local.games.iter().map(|g| (g.app_id, g)).collect();
    let mut out = Vec::new();
    if let Some(apps) = &state.apps {
        for a in apps.values() {
            if a.listed() || (!a.is_dlc() && installed.contains_key(&a.app_id)) {
                out.push(Entry { app_id: a.app_id, name: &a.name, installed: installed.remove(&a.app_id), owned: Some(a) });
            }
        }
    }
    // Append unmatched installs once, in disk order, without searching the owned list again.
    for g in &local.games {
        if installed.remove(&g.app_id).is_some() {
            out.push(Entry { app_id: g.app_id, name: &g.name, installed: Some(g), owned: None });
        }
    }
    out
}

/// One game of yours by id, also one [`entries`] leaves out (a free game
/// every account has): its page still opens, to install it.
pub fn entry<'a>(state: &'a client::State, local: &'a local::LocalState, id: model::AppId) -> Option<Entry<'a>> {
    let installed = local.games.iter().find(|g| g.app_id == id);
    let owned = state.apps.as_ref().and_then(|a| a.get(&id)).filter(|a| !a.is_dlc());
    let name = owned.map(|a| a.name.as_str()).or(installed.map(|g| g.name.as_str()))?;
    Some(Entry { app_id: id, name, installed, owned })
}

/// A menu of a SteamID's formats (64-bit, SteamID3, STEAM_0, friend code,
/// profile link), each with its value; the clicked one is copied. Returns
/// what was copied, for a "copied" message.
pub(crate) fn steam_id_menu(ui: &mut egui::Ui, t: &ui::Theme, id: u64) -> Option<String> {
    use ui::widgets as w;
    let c = &t.components.menu_item;
    let pad = t.padding_of(c).x;
    let name_font = t.font_of(c);
    let value_font = egui::FontId::new(t.typography.body_s.size, t.typography.body_s.weight.family());
    let rows: Vec<(String, String)> = model::steam_id_formats(id)
        .into_iter()
        .map(|(name, value)| {
            let label = match name {
                "friend_code" => i18n::t!("Friend code").to_string(),
                "link" => i18n::t!("Profile link").to_string(),
                other => other.to_string(),
            };
            (label, value)
        })
        .collect();
    // As wide as the longest value (the profile link), within reason; a
    // value that still doesn't fit is cut with "…" and shown whole on hover.
    let painter = ui.painter().clone();
    let measure = |s: &str, f: &egui::FontId| painter.layout_no_wrap(s.to_string(), f.clone(), egui::Color32::PLACEHOLDER).size().x;
    let widest = rows.iter().map(|(l, v)| measure(l, &name_font).max(measure(v, &value_font))).fold(0.0, f32::max);
    let screen = ui.ctx().content_rect().width();
    let width = (widest + pad * 2.0).clamp(t.dense(240.0), t.dense(460.0).min(screen - 32.0).max(t.dense(200.0)));
    let height = t.height_of(c, 38.0) + t.typography.body_s.size + 2.0;
    let mut copied = None;
    for (label, value) in rows {
        let (rect, r) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
        let look = t.look(c, w::interact(ui, &r, false));
        w::paint_box(ui, t, rect, c, &look, 0.0);
        let inner = rect.width() - pad * 2.0;
        let name = crate::builtin::friends::fit(ui, label.clone(), name_font.clone(), look.text, inner);
        let shown = crate::builtin::friends::fit(ui, value.clone(), value_font.clone(), t.text_dim, inner);
        let cut = shown.size().x + 1.0 < measure(&value, &value_font);
        let gap = 2.0;
        let top = rect.center().y - (name.size().y + gap + shown.size().y) / 2.0;
        let nh = name.size().y;
        ui.painter().galley(egui::pos2(rect.left() + pad, top), name, look.text);
        ui.painter().galley(egui::pos2(rect.left() + pad, top + nh + gap), shown, t.text_dim);
        let r = r.on_hover_cursor(egui::CursorIcon::PointingHand);
        let r = if cut { r.on_hover_text(&value) } else { r };
        if r.clicked() {
            ui.ctx().copy_text(value);
            copied = Some(label);
            ui.close();
        }
    }
    copied
}

#[cfg(test)]
mod steam_input_tests {
    use super::*;

    #[test]
    fn only_games_with_a_choice_are_sent() {
        let games = [(1, 0), (2, 1), (3, 2)].map(|(id, controller)| (id, GameSettings { controller, ..Default::default() }));
        assert_eq!(steam_input_choices(&HashMap::from(games)), (vec![2], vec![3]));
    }
}

#[cfg(test)]
mod install_library_tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn installs_go_to_a_library_this_account_can_write() {
        let (c, d) = (PathBuf::from("C:/Steam"), PathBuf::from("D:/SteamLibrary"));
        let libs = vec![c.clone(), d.clone()];
        let free = |l: &PathBuf| if *l == d { 900 } else { 100 };
        // D has more room, but only administrators can write there.
        assert_eq!(InstallDialog::pick_library(&libs, std::slice::from_ref(&d), |_| false, free), c);
        // Even when it has the game's files.
        assert_eq!(InstallDialog::pick_library(&libs, std::slice::from_ref(&d), |l| *l == d, free), c);
        // Both writable: as before (the files, else the most room).
        assert_eq!(InstallDialog::pick_library(&libs, &[], |_| false, free), d);
        assert_eq!(InstallDialog::pick_library(&libs, &[], |l| *l == c, free), c);
        // None writable: still a choice (the window says why it can't go on).
        assert_eq!(InstallDialog::pick_library(&libs, &libs, |_| false, free), d);
    }
}
