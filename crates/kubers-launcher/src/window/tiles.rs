//! Things side by side: as many columns as there is room for.

use eframe::egui::{Align, Layout, Rect, Response, Sense, Stroke, StrokeKind, Ui, UiBuilder, vec2};
use kubers_look::style;

const GAP: f32 = 14.0;

#[derive(Clone, Copy)]
pub(super) struct Tiles {
    pub(super) columns: usize,
    width: f32,
    height: f32,
}

impl Tiles {
    /// Tiles of a height, each at least as wide as told.
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a window holds a handful of columns"
    )]
    pub(super) fn new(ui: &Ui, least: f32, height: f32) -> Self {
        let room = ui.available_width();
        let columns = (((room + GAP) / (least + GAP)) as usize).max(1);
        let width = (room - GAP * (columns - 1) as f32) / columns as f32;
        Self {
            columns,
            width,
            height,
        }
    }

    /// Just so many tiles, that take all of the width if there is room for each.
    pub(super) fn few(ui: &Ui, count: usize, least: f32, height: f32) -> Self {
        let tiles = Self::new(ui, least, height);
        let widest = ui.available_width() / f32::from(u8::try_from(count).unwrap_or(u8::MAX));
        if tiles.columns < count {
            tiles
        } else {
            Self::new(ui, widest - GAP, height)
        }
    }

    /// Shows tiles until all are there.
    pub(super) fn show(
        self,
        ui: &mut Ui,
        count: usize,
        mut tile: impl FnMut(&mut Ui, Rect, usize),
    ) {
        for row in 0..count.div_ceil(self.columns) {
            self.row(ui, row, count, &mut tile);
            ui.add_space(GAP - ui.spacing().item_spacing.y);
        }
    }

    /// Shows one row of them.
    pub(super) fn row(
        self,
        ui: &mut Ui,
        row: usize,
        count: usize,
        mut tile: impl FnMut(&mut Ui, Rect, usize),
    ) {
        let size = vec2(ui.available_width(), self.height);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let ui = &mut ui.new_child(UiBuilder::new().max_rect(rect));
        let mut left = rect.min;
        let first = row * self.columns;
        for at in first..count.min(first + self.columns) {
            tile(
                ui,
                Rect::from_min_size(left, vec2(self.width, self.height)),
                at,
            );
            left.x += self.width + GAP;
        }
    }
}

/// Shows something in a part of the window, from left to right.
pub(super) fn inside<R>(ui: &mut Ui, rect: Rect, content: impl FnOnce(&mut Ui) -> R) -> R {
    let layout = Layout::left_to_right(Align::Center);
    // A child leaves alone where the next thing goes.
    content(&mut ui.new_child(UiBuilder::new().max_rect(rect).layout(layout)))
}

/// Lays a card into a place, that is lit when it can be clicked.
pub(super) fn card(ui: &Ui, rect: Rect, response: Option<&Response>) {
    let is_lit = response.is_some_and(|response| response.hovered() || response.has_focus());
    let fill = if is_lit { style::RAISED } else { style::PANEL };
    ui.painter().rect_filled(rect, 12.0, fill);
    outline(ui, rect, is_lit);
}

pub(super) fn outline(ui: &Ui, rect: Rect, is_lit: bool) {
    let line = if is_lit {
        Stroke::new(1.5, style::KUBERS)
    } else {
        Stroke::new(1.0, style::LINE.gamma_multiply(0.6))
    };
    ui.painter()
        .rect_stroke(rect, 12.0, line, StrokeKind::Inside);
}
