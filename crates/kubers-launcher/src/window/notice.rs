//! What is told over the screen, and how reports look.

use eframe::egui::{Context, Id, Modal, RichText, ScrollArea, Sides, Ui};
use kubers_look::icon::Icon;
use kubers_look::{show, style};

use super::discover::drawable;
use super::{Notice, Window, label, soft};
use crate::ByHand;
use crate::words::Labels;

impl Window {
    pub(crate) fn notice(&mut self, ctx: &Context) {
        let Some(notice) = &self.notice else {
            return;
        };
        let labels = self.labels;
        let mut again = None;
        let shown = Modal::new(Id::unique("notice"))
            .frame(style::card().inner_margin(24))
            .show(ctx, |ui| {
                ui.set_width(620.0);
                match notice {
                    Notice::Crash { folder, report } => {
                        title(ui, Icon::Problem, labels.crashed);
                        report_text(ui, report, 380.0);
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui
                                .add(style::main_action(Icon::Again, labels.play_again))
                                .clicked()
                            {
                                again = Some(folder.clone());
                            }
                            if ui
                                .add(style::action(Icon::Copy, labels.copy_report))
                                .clicked()
                            {
                                ui.ctx().copy_text(report.clone());
                            }
                            if ui
                                .add(style::action(Icon::Report, labels.crash_reports))
                                .clicked()
                            {
                                let game = self.instances.iter().flatten();
                                let mut game = game.filter(|each| each.folder == *folder);
                                if let Some(instance) = game.next() {
                                    show(&instance.game);
                                }
                            }
                            ui.button(labels.close).clicked()
                        })
                        .inner
                    }
                    Notice::ByHand(files) => {
                        title(ui, Icon::Download, labels.by_hand);
                        ui.label(soft(labels.by_hand_about));
                        ui.add_space(6.0);
                        let area = ScrollArea::vertical().max_height(330.0);
                        area.show(ui, |ui| {
                            for file in files {
                                by_hand(ui, labels, file);
                            }
                        });
                        ui.add_space(8.0);
                        ui.button(labels.close).clicked()
                    }
                }
            });
        if shown.inner || shown.should_close() || again.is_some() {
            self.notice = None;
        }
        if let Some(folder) = again {
            self.play(&folder);
        }
    }
}

/// One file to download, with the way to it and where it goes.
fn by_hand(ui: &mut Ui, labels: &Labels, file: &ByHand) {
    Sides::new().shrink_left().height(38.0).show(
        ui,
        |ui| ui.add(label(drawable(ui.ctx(), &file.name).into())),
        |ui| {
            if ui
                .add(style::action(Icon::Folder, labels.its_folder))
                .clicked()
            {
                show(&file.folder);
            }
            if ui
                .add(style::main_action(Icon::Page, labels.page))
                .clicked()
            {
                show(&file.page);
            }
        },
    );
}

fn title(ui: &mut Ui, icon: Icon, text: &str) {
    ui.horizontal(|ui| {
        ui.add(icon.image(24.0, style::WARNING));
        ui.label(style::heading(text, 21.0));
    });
    ui.add_space(4.0);
}

/// What kubers found out, as it words it.
pub(super) fn report_text(ui: &mut Ui, report: &str, height: f32) {
    let area = ScrollArea::vertical().max_height(height);
    area.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 5.0;
        for line in report.trim().lines() {
            let text = line.trim();
            // These marks say what is wrong, and what to do about it. The
            // window's letters do not have them, so colors say it instead.
            if text.is_empty() {
                ui.add_space(4.0);
            } else if let Some(problem) = text.strip_prefix('✗') {
                ui.label(style::heading(problem.trim(), 16.0).color(style::WARNING));
            } else if let Some(way_out) = text.strip_prefix('→') {
                ui.label(RichText::new(way_out.trim()).color(style::KUBERS));
            } else if text.starts_with("https://") {
                if ui.link(text).clicked() {
                    show(text);
                }
            } else {
                ui.label(line);
            }
        }
    });
}
