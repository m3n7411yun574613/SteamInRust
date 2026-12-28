//! BLACKSITE Operations: on-demand local diagnostics.
//!
//! This page samples process memory only while it is visible. It reuses the
//! existing Windows memory API in `memlog` and does not create a worker,
//! timer thread, network request or permanently running monitor.

use extensions::{Ctx, Extension, Manifest, PageSpec};
use i18n::t;
use ui::{Theme, icons, widgets as w};

#[derive(Default)]
pub struct Operations {
    last_sample: f64,
    private_bytes: u64,
    working_set: u64,
    texture_count: usize,
    texture_bytes: u64,
    memory_supported: bool,
}

impl Operations {
    fn sample(&mut self, now: f64) {
        if self.last_sample == 0.0 || now - self.last_sample >= 1.0 {
            let (private, working) = crate::memlog::process_memory();
            self.private_bytes = private;
            self.working_set = working;
            (self.texture_count, self.texture_bytes) = crate::texture_cache::stats();
            self.memory_supported = private > 0 || working > 0;
            self.last_sample = now.max(0.001);
        }
    }

    fn metric(ui: &mut egui::Ui, theme: &Theme, label: &str, value: &str, detail: &str) {
        w::card(theme).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            w::caption(ui, theme, label);
            ui.add_space(theme.spacing.xs);
            ui.label(w::heading_m(theme, value, theme.text));
            ui.label(w::body_s(theme, detail, theme.text_dim));
        });
    }
}

impl Extension for Operations {
    fn manifest(&self) -> Manifest {
        Manifest {
            id: "operations",
            name: "Operations",
            author: "BLACKSITE",
            description: "On-demand local client diagnostics",
            core: true,
            ..Manifest::DEFAULT
        }
    }

    fn pages(&self) -> Vec<PageSpec> {
        vec![PageSpec::new("operations", "Operations", icons::CHART_BAR).hidden().order(950)]
    }

    fn page_bar(&mut self, _page: &str, ui: &mut egui::Ui, ctx: &mut Ctx) -> bool {
        w::caption(ui, ctx.theme, "BLACKSITE");
        ui.label(w::body_s(ctx.theme, "/", ctx.theme.text_faint));
        ui.label(w::body_m(ctx.theme, t!("Operations"), ctx.theme.text));
        true
    }

    fn page(&mut self, _page: &str, ui: &mut egui::Ui, ctx: &mut Ctx) {
        let theme = ctx.theme.clone();
        let now = ui.input(|input| input.time);
        self.sample(now);
        // The one-second refresh exists only while Operations is on screen.
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));

        let active_downloads = ctx
            .state
            .downloads
            .values()
            .filter(|download| {
                !matches!(download.phase, model::DownloadPhase::Done | model::DownloadPhase::Failed)
                    && !download.verifying()
            })
            .count();

        let installed_games = ctx.local.games.len();
        let owned_games = ctx
            .state
            .apps
            .as_ref()
            .map(|apps| apps.values().filter(|app| app.listed()).count())
            .unwrap_or_default();

        let session = if ctx.state.online() { t!("Connected") } else { t!("Offline") };
        let account = if ctx.state.account.is_empty() {
            t!("Not signed in").to_owned()
        } else {
            ctx.state.account.clone()
        };

        let (private, working) = if self.memory_supported {
            (
                ::ui::bytes(self.private_bytes),
                ::ui::bytes(self.working_set),
            )
        } else {
            (t!("Unavailable").to_owned(), t!("Unavailable").to_owned())
        };

        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            w::centered(ui, 1120.0, theme.spacing.xl, |ui| {
                ui.add_space(theme.spacing.lg);
                w::page_title(
                    ui,
                    &theme,
                    &t!("Operations"),
                    Some(&t!("A live view of this client. Sampling pauses when you leave this page.")),
                );

                ui.columns(2, |columns| {
                    Self::metric(
                        &mut columns[0],
                        &theme,
                        &t!("Steam session"),
                        &session,
                        &account,
                    );
                    Self::metric(
                        &mut columns[1],
                        &theme,
                        &t!("Active downloads"),
                        &active_downloads.to_string(),
                        &t!("Queued, downloading or updating"),
                    );
                });
                ui.add_space(theme.spacing.sm);
                ui.columns(2, |columns| {
                    Self::metric(
                        &mut columns[0],
                        &theme,
                        &t!("Installed games"),
                        &installed_games.to_string(),
                        &t!("Detected in local Steam libraries"),
                    );
                    Self::metric(
                        &mut columns[1],
                        &theme,
                        &t!("Owned games"),
                        &owned_games.to_string(),
                        &t!("Visible in this account library"),
                    );
                });

                ui.add_space(theme.spacing.lg);
                w::section(ui, &theme, &t!("Resource usage"), None);
                ui.add_space(theme.spacing.xs);
                ui.columns(2, |columns| {
                    Self::metric(
                        &mut columns[0],
                        &theme,
                        &t!("Private bytes"),
                        &private,
                        &t!("Memory committed to this process"),
                    );
                    Self::metric(
                        &mut columns[1],
                        &theme,
                        &t!("Working set"),
                        &working,
                        &t!("Physical memory currently resident"),
                    );
                });
                ui.add_space(theme.spacing.lg);
                w::section(ui, &theme, &t!("Image cache"), None);
                ui.add_space(theme.spacing.xs);
                ui.columns(2, |columns| {
                    Self::metric(
                        &mut columns[0],
                        &theme,
                        &t!("Cached textures"),
                        &self.texture_count.to_string(),
                        &t!("Currently retained texture handles"),
                    );
                    Self::metric(
                        &mut columns[1],
                        &theme,
                        &t!("Texture cache estimate"),
                        &::ui::bytes(self.texture_bytes),
                        &t!("Estimated RGBA bytes, not total GPU memory"),
                    );
                });
                ui.add_space(theme.spacing.sm);
                ui.label(w::body_s(
                    &theme,
                    t!("CPU and total GPU memory are not reported until reliable measurements are available."),
                    theme.text_faint,
                ));
            });
        });
    }
}
