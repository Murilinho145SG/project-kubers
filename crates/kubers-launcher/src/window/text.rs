//! Showing what authors write about their mods.

use std::sync::Arc;

use eframe::egui::{
    Align, CornerRadius, Image, Label, Layout, Link, Response, RichText, Sense, Ui, vec2,
};
use kubers_look::style;
use kubers_look::tip::Tip;

use crate::pictures::{Look, Pictures};
use crate::prose::{Block, Kind, Part, Piece};
use crate::{Backend, Picture};

/// The height of a picture that is not there yet.
const PLACE: f32 = 20.0;

pub(super) fn show(
    ui: &mut Ui,
    pictures: &mut Pictures,
    backend: &Arc<dyn Backend>,
    text: &[Block],
) {
    ui.spacing_mut().item_spacing.y = 10.0;
    for block in text {
        let Block::Text { kind, parts } = block else {
            ui.separator();
            continue;
        };
        let mut writer = Writer {
            pictures: &mut *pictures,
            backend,
            size: match kind {
                Kind::Heading(1) => 24.0,
                Kind::Heading(2) => 20.0,
                Kind::Heading(_) => 17.0,
                _ => 14.5,
            },
            is_heading: matches!(kind, Kind::Heading(_)),
        };
        match kind {
            Kind::Plain => writer.write(ui, parts),
            Kind::Heading(_) => {
                ui.add_space(6.0);
                writer.write(ui, parts);
            }
            Kind::Code => {
                style::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    writer.write(ui, parts);
                });
            }
            Kind::Item { depth, mark } => {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(f32::from((*depth).min(6)) * 18.0 - 10.0);
                    let width = vec2(22.0, 0.0);
                    ui.allocate_ui(width, |ui| {
                        ui.set_min_width(width.x);
                        ui.label(RichText::new(mark).size(14.5).color(style::KUBERS));
                    });
                    writer.write(ui, parts);
                });
            }
        }
    }
}

struct Writer<'a> {
    pictures: &'a mut Pictures,
    backend: &'a Arc<dyn Backend>,
    size: f32,
    is_heading: bool,
}

impl Writer<'_> {
    /// Writes one text, whose parts follow each other as far as a line goes.
    fn write(&mut self, ui: &mut Ui, parts: &[Part]) {
        let layout = Layout::left_to_right(Align::Max).with_main_wrap(true);
        let room = vec2(ui.available_width(), 0.0);
        for line in parts.split(|part| part.what == Piece::Break) {
            ui.allocate_ui_with_layout(room, layout, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 6.0);
                for part in line {
                    self.part(ui, part);
                }
            });
        }
    }

    fn part(&mut self, ui: &mut Ui, part: &Part) {
        let response = match &part.what {
            Piece::Break => return,
            Piece::Words {
                text,
                is_strong,
                is_slanted,
                is_code,
            } => {
                let mut shown = RichText::new(text).size(self.size).color(style::TEXT);
                if *is_strong || self.is_heading {
                    shown = shown.family(style::strong());
                }
                if *is_slanted {
                    shown = shown.italics();
                }
                if *is_code {
                    shown = shown.monospace().size(self.size - 1.0);
                }
                write(ui, shown, part.link.is_some())
            }
            Piece::Picture {
                address,
                about,
                width,
            } => {
                let picture = Picture::Large(address.clone());
                match self.pictures.look(ui.ctx(), self.backend, picture) {
                    Look::Waiting => ui.allocate_response(vec2(0.0, PLACE), Sense::hover()),
                    Look::There(picture) => {
                        let size = picture.resolution_vec2();
                        let wanted = width.map_or(size.x, f32::from).min(size.x);
                        let wide = wanted.min(ui.max_rect().width()).max(1.0);
                        let sense = part
                            .link
                            .as_ref()
                            .map_or(Sense::hover(), |_| Sense::click());
                        let image = Image::new(picture)
                            .fit_to_exact_size(size * (wide / size.x))
                            .corner_radius(CornerRadius::same(4))
                            .sense(sense);
                        ui.add(image)
                    }
                    // Only a link is worth telling of then.
                    Look::Missing if part.link.is_some() && !about.is_empty() => {
                        write(ui, RichText::new(about).size(self.size), true)
                    }
                    Look::Missing => return,
                }
            }
        };
        if let Some(link) = &part.link
            && response.tip(link).clicked()
        {
            kubers_look::show(link);
        }
    }
}

fn write(ui: &mut Ui, text: RichText, is_link: bool) -> Response {
    if is_link {
        ui.add(Link::new(text.color(style::KUBERS)))
    } else {
        ui.add(Label::new(text).wrap())
    }
}
