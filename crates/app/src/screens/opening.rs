//! The opening screen (`a.gq`): new game, saved game, editor, patches and exit, in the app's own
//! look instead of the game's picture (`aiconsj/tela_inicial.jpg`). A shortcut to the latest
//! career of this app comes first, and the Editor and data sources (Patches) come after the saved
//! games.

use std::path::PathBuf;

use brasfoot_i18n::{Translator, args};
use brasfoot_persistence::native::SaveMeta;
use eframe::egui;

use crate::Navigation;
use crate::career::{Career, CareerError, own_saves};
use crate::format;
use crate::game_files::GameFiles;
use crate::screens::menu::{self, Glyph};
use crate::theme;

pub struct OpeningScreen {
    latest: Option<(PathBuf, SaveMeta)>,
    error: Option<String>,
    #[cfg(not(target_arch = "wasm32"))]
    updates_open: bool,
}

impl OpeningScreen {
    pub fn new() -> Self {
        OpeningScreen {
            latest: own_saves().into_iter().next(),
            error: None,
            #[cfg(not(target_arch = "wasm32"))]
            updates_open: false,
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn with_updates_open() -> Self {
        OpeningScreen { updates_open: true, ..OpeningScreen::new() }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, t: &Translator, files: &GameFiles) -> Navigation {
        let mut navigation = Navigation::Stay;
        menu::page(ui, 920.0, |ui| {
            ui.add_space(28.0);
            menu::brand(ui, t, Some(&t.text("opening-subtitle", None)));
            ui.add_space(24.0);

            #[cfg(not(target_arch = "wasm32"))]
            {
                let asked = crate::screens::updates::banner(ui, t);
                self.updates_open |= asked.open_window;
                if asked.restart {
                    crate::updater::restart(ui.ctx());
                }
            }
            if let Some(e) = &self.error {
                menu::error(ui, e);
            }

            ui.columns(if self.latest.is_some() { 2 } else { 1 }, |cols| {
                if let Some((path, meta)) = &self.latest {
                    let detail = t.text(
                        "opening-continue-detail",
                        Some(&args([
                            ("club", meta.club.clone()),
                            ("season", meta.season.to_string()),
                            ("date", format::iso_date_medium(t, &meta.date)),
                        ])),
                    );
                    if menu::row(&mut cols[0], Glyph::Play, &t.text("opening-continue", None), &detail, true, true).clicked() {
                        match Career::open(path, files) {
                            Ok(c) => navigation = Navigation::OpenCareer(c),
                            Err(CareerError::Read(why)) => self.error = Some(t.text("start-error-read", Some(&args([("reason", why)])))),
                            Err(CareerError::NotPortedYet(what)) => self.error = Some(what),
                        }
                    }
                }
                let idx = if self.latest.is_some() { 1 } else { 0 };
                if menu::row(
                    &mut cols[idx],
                    Glyph::Ball,
                    &t.text("opening-new-game", None),
                    &t.text("opening-new-game-detail", None),
                    self.latest.is_none(),
                    true,
                )
                .clicked()
                {
                    navigation = Navigation::NewGame;
                }
            });

            ui.add_space(16.0);

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(10.0, 10.0);
                let btn = |ui: &mut egui::Ui, label: String| {
                    ui.add_sized([165.0, 44.0], egui::Button::new(egui::RichText::new(label).font(theme::bold(13.5))))
                };

                if btn(ui, t.text("opening-saved-game", None)).clicked() {
                    navigation = Navigation::SavedGame;
                }
                if btn(ui, t.text("opening-multiplayer", None)).clicked() {
                    navigation = Navigation::Multiplayer;
                }
                if btn(ui, t.text("opening-editor", None)).clicked() {
                    navigation = Navigation::Editor;
                }
                if btn(ui, t.text("opening-patches", None)).clicked() {
                    navigation = Navigation::Patches;
                }
                if btn(ui, t.text("opening-support", None)).clicked() {
                    navigation = Navigation::Support;
                }
                #[cfg(not(target_arch = "wasm32"))]
                if btn(ui, t.text("opening-updates", None)).clicked() {
                    self.updates_open = true;
                }
                #[cfg(not(target_arch = "wasm32"))]
                if btn(ui, t.text("opening-exit", None)).clicked() {
                    navigation = Navigation::Exit;
                }
            });

            ui.add_space(20.0);
            ui.vertical_centered(|ui| {
                let version = t.text("opening-version", Some(&args([("version", env!("CARGO_PKG_VERSION").to_owned())])));
                ui.label(egui::RichText::new(version).font(theme::regular(11.0)).color(theme::MUTED));
            });
        });
        #[cfg(not(target_arch = "wasm32"))]
        if crate::screens::updates::window(&ui.ctx().clone(), t, &mut self.updates_open) {
            crate::updater::restart(ui.ctx());
        }
        navigation
    }
}