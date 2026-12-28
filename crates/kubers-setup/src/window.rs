//! How the window looks.

mod stack;
mod style;

use std::path::Path;
use std::process::Command;
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use eframe::egui::{
    Align, Button, CentralPanel, Context, Frame, Id, Label, Layout, Margin, Modal, Panel, RichText,
    ScrollArea, Sides, TextEdit, Ui, ViewportBuilder, vec2,
};
use eframe::{App, NativeOptions};

use crate::desk::{Desk, News, Row};
use crate::launchers::{self, Launcher};
use crate::words::{Words, words};
use crate::{Setup, SetupError};

const PRISM: &str = "https://prismlauncher.org/download/";

/// How high the three lines of an instance are.
const ROW: f32 = 66.0;

/// How often to look whether the launcher has been closed.
const LOOK_AGAIN: Duration = Duration::from_secs(2);

pub(crate) fn open(setup: Setup) -> Result<(), SetupError> {
    let options = NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("kubers")
            .with_app_id("kubers")
            .with_inner_size(vec2(820.0, 640.0))
            .with_min_inner_size(vec2(600.0, 440.0)),
        ..NativeOptions::default()
    };
    let words = words(setup.language);
    let desk = Desk::new(setup, launchers::find());
    eframe::run_native(
        "kubers",
        options,
        Box::new(move |creation| {
            style::apply(&creation.egui_ctx);
            Ok(Box::new(Window {
                desk,
                words,
                watch: Watch::default(),
                draft: None,
                folder: String::new(),
            }))
        }),
    )
    .map_err(|error| SetupError::Window(error.to_string()))
}

struct Window {
    desk: Desk,
    words: &'static dyn Words,
    watch: Watch,
    /// The new instance that the player is filling in.
    draft: Option<Draft>,
    /// The launcher's folder, as far as it is typed.
    folder: String,
}

struct Draft {
    name: String,
    version: usize,
}

/// Follows whether the launcher is open, away from the window's own thread.
#[derive(Default)]
struct Watch {
    is_open: bool,
    last: Option<Instant>,
    answer: Option<Receiver<bool>>,
}

impl Watch {
    fn look(&mut self, ctx: &Context, launcher: &Launcher) {
        if let Some(is_open) = self
            .answer
            .as_ref()
            .and_then(|answer| answer.try_recv().ok())
        {
            self.is_open = is_open;
            self.answer = None;
        }
        let is_due = self.last.is_none_or(|last| last.elapsed() >= LOOK_AGAIN);
        if is_due && self.answer.is_none() {
            let (send, answer) = channel();
            let (launcher, ctx) = (launcher.clone(), ctx.clone());
            self.last = Some(Instant::now());
            self.answer = Some(answer);
            thread::spawn(move || {
                // The window may have been closed by now.
                let _ = send.send(launcher.is_open());
                ctx.request_repaint();
            });
        }
        ctx.request_repaint_after(LOOK_AGAIN);
    }
}

impl App for Window {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        if let Some(launcher) = self.desk.launcher() {
            self.watch.look(ui.ctx(), launcher);
        }
        let edge = Frame::new()
            .fill(style::BACKGROUND)
            .inner_margin(Margin::symmetric(28, 20));
        Panel::top("top")
            .frame(edge)
            .show_separator_line(false)
            .show(ui, |ui| self.top(ui));
        if self.desk.news.is_some() {
            Panel::bottom("news")
                .frame(edge)
                .show_separator_line(false)
                .show(ui, |ui| self.news(ui));
        }
        let list = edge.inner_margin(Margin {
            top: 0,
            bottom: 0,
            ..edge.inner_margin
        });
        CentralPanel::default().frame(list).show(ui, |ui| {
            if self.desk.launcher().is_some() {
                self.instances(ui);
            } else {
                self.no_launcher(ui);
            }
        });
        self.draft(ui.ctx());
    }
}

impl Window {
    fn launcher_name(&self) -> &'static str {
        self.desk.launcher().map_or("", Launcher::name)
    }

    fn top(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            stack::logo(ui, 72.0);
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.add_space(6.0);
                ui.label(style::heading(self.words.title(), 26.0));
                ui.label(RichText::new(self.words.intro()).color(style::SOFT));
            });
        });
        if self.desk.launcher().is_none() {
            return;
        }
        ui.add_space(8.0);
        let (words, can_change) = (self.words, !self.watch.is_open);
        let ((), wants_new) = Sides::new().shrink_left().show(
            ui,
            |ui| self.launchers(ui),
            |ui| {
                let button = style::main_button(words.new_instance());
                ui.add_enabled(can_change, button).clicked()
            },
        );
        if wants_new {
            self.draft = Some(Draft {
                name: "kubers".into(),
                version: 0,
            });
        }
        let launcher = self.launcher_name();
        if self.watch.is_open {
            style::notice(style::WARNING).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(self.words.launcher_open(launcher));
            });
        } else if self.desk.is_outdated {
            let ((), wants_update) = style::notice(style::KUBERS)
                .show(ui, |ui| {
                    Sides::new().shrink_left().show(
                        ui,
                        |ui| {
                            ui.label(self.words.outdated(launcher));
                        },
                        |ui| ui.button(self.words.update()).clicked(),
                    )
                })
                .inner;
            if wants_update {
                self.desk.update();
            }
        }
    }

    /// One launcher is only named; of several, the player picks.
    fn launchers(&mut self, ui: &mut Ui) {
        if self.desk.launchers.len() == 1 {
            ui.label(style::heading(self.launcher_name(), 16.0));
            return;
        }
        let mut chosen = self.desk.chosen;
        for (at, launcher) in self.desk.launchers.iter().enumerate() {
            ui.selectable_value(&mut chosen, at, launcher.name());
        }
        if chosen != self.desk.chosen {
            self.watch = Watch::default();
            self.desk.choose(chosen);
        }
    }

    fn instances(&mut self, ui: &mut Ui) {
        if self.desk.rows.is_empty() {
            ui.add_space(40.0);
            let text = self.words.no_instances(self.launcher_name());
            ui.vertical_centered(|ui| ui.label(RichText::new(text).color(style::SOFT)));
            return;
        }
        let mut switched = None;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for row in &self.desk.rows {
                ui.push_id(&row.instance.folder, |ui| {
                    if self.row(ui, row) {
                        switched = Some(row.instance.clone());
                    }
                });
            }
        });
        if let Some(instance) = switched {
            self.desk.switch(&instance);
        }
    }

    /// Shows an instance, and tells whether the player used its switch.
    fn row(&self, ui: &mut Ui, row: &Row) -> bool {
        let has_kubers = row.instance.has_kubers;
        let can_switch = !self.watch.is_open && (has_kubers || row.can_have_kubers());
        let left = |ui: &mut Ui| {
            let help = row.game.as_ref().map(|game| game.help);
            stack::layers(ui, 48.0, help, has_kubers);
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.horizontal(|ui| {
                    ui.add(Label::new(style::heading(&row.instance.name, 15.0)).truncate());
                    let folder = row.instance.folder.file_name();
                    if let Some(folder) = folder.filter(|_| self.desk.has_namesake(&row.instance)) {
                        let folder = RichText::new(folder.to_string_lossy()).size(13.0);
                        ui.add(Label::new(folder.color(style::SOFT)).truncate());
                    }
                });
                if let Some(game) = &row.game {
                    let minecraft = &game.minecraft;
                    let about = match &game.loader {
                        Some((loader, version)) => {
                            format!("Minecraft {minecraft} · {loader} {version}")
                        }
                        None => format!("Minecraft {minecraft}"),
                    };
                    ui.add(Label::new(RichText::new(about).size(13.0)).truncate());
                }
                let help = help.map(|help| self.words.help(help));
                let help = help.unwrap_or_else(|| self.words.unknown_game().into());
                let help = RichText::new(help).size(13.0).color(style::SOFT);
                ui.add(Label::new(help).truncate());
            });
        };
        let right = |ui: &mut Ui| {
            let is_switched = ui
                .add_enabled_ui(can_switch, |ui| style::switch(ui, has_kubers).clicked())
                .inner;
            if has_kubers {
                self.mods_button(ui, row);
            }
            is_switched
        };
        style::card()
            .show(ui, |ui| {
                let sides = Sides::new().shrink_left().height(ROW);
                sides.show(ui, left, right).1
            })
            .inner
    }

    /// Opens the mods folder. It is there only once the game has been opened,
    /// or when kubers made the instance.
    fn mods_button(&self, ui: &mut Ui, row: &Row) {
        let Some(game) = row.game.as_ref().filter(|game| game.mods.is_dir()) else {
            return;
        };
        if ui.button(self.words.mods_folder()).clicked() {
            show(game.mods.as_os_str());
        }
    }

    fn news(&self, ui: &mut Ui) {
        let Some(news) = &self.desk.news else {
            return;
        };
        let color = match news {
            News::Failed(_) | News::NoLauncherThere => style::WARNING,
            _ => style::KUBERS,
        };
        style::notice(color).show(ui, |ui| {
            Sides::new().shrink_left().wrap().show(
                ui,
                |ui| ui.label(self.words.news(news, self.launcher_name())),
                |ui| {
                    if let News::Created(row) = news {
                        self.mods_button(ui, row);
                    }
                },
            );
        });
    }

    fn no_launcher(&mut self, ui: &mut Ui) {
        style::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(style::heading(self.words.no_launcher(), 18.0));
            ui.label(RichText::new(self.words.which_launchers()).color(style::SOFT));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let get = ui.add(style::main_button(self.words.get_prism()));
                if get.clicked() {
                    show(PRISM.as_ref());
                }
                if ui.button(self.words.search_again()).clicked() {
                    self.desk.search();
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let field = TextEdit::singleline(&mut self.folder)
                    .hint_text(self.words.folder_hint())
                    .margin(vec2(10.0, 7.0))
                    .desired_width(360.0);
                ui.add(field);
                let is_typed = !self.folder.trim().is_empty();
                let button = ui.add_enabled(is_typed, Button::new(self.words.use_folder()));
                if button.clicked() {
                    self.desk.add(Path::new(self.folder.trim()));
                }
            });
        });
    }

    fn draft(&mut self, ctx: &Context) {
        let Some(draft) = &mut self.draft else {
            return;
        };
        let (words, versions) = (self.words, self.desk.versions());
        let shown = Modal::new(Id::unique("draft"))
            .frame(style::card().inner_margin(24))
            .show(ctx, |ui| {
                ui.set_width(420.0);
                ui.label(style::heading(words.new_instance(), 20.0));
                ui.add_space(8.0);
                ui.label(words.name());
                let field = TextEdit::singleline(&mut draft.name).margin(vec2(10.0, 7.0));
                ui.add(field.desired_width(f32::INFINITY));
                ui.add_space(8.0);
                ui.label(words.version());
                ui.horizontal(|ui| {
                    for (at, version) in versions.iter().enumerate() {
                        ui.selectable_value(&mut draft.version, at, &version.minecraft);
                    }
                });
                if let Some(version) = versions.get(draft.version) {
                    let help = words.help(version.help);
                    ui.label(RichText::new(help).size(13.0).color(style::SOFT));
                }
                ui.add_space(12.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let is_named = !draft.name.trim().is_empty();
                    let create = style::main_button(words.create());
                    let create = ui.add_enabled(is_named, create).clicked();
                    (create, ui.button(words.cancel()).clicked())
                })
                .inner
            });
        let (wants_it, is_cancelled) = shown.inner;
        if wants_it {
            let name = draft.name.trim().to_owned();
            let version = versions.get(draft.version);
            let minecraft = version.map(|version| version.minecraft.clone());
            self.draft = None;
            if let Some(minecraft) = minecraft {
                self.desk.create(&name, &minecraft);
            }
        } else if is_cancelled || shown.should_close() {
            self.draft = None;
        }
    }
}

/// Opens a folder or a page with what the system has for it.
fn show(what: &std::ffi::OsStr) {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    // Without that program there is nothing better to do, and nothing is lost.
    let _ = Command::new(program).arg(what).spawn();
}
