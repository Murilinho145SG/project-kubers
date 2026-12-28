//! Things side by side: as many columns as there is room for.

use std::ops::Range;

use eframe::egui::{
    Align, Layout, Rect, Response, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, vec2,
};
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

    /// Shows tiles that may be very many: only those in sight are made. Tells
    /// which these were.
    pub(super) fn scroll(
        self,
        ui: &mut Ui,
        area: ScrollArea,
        count: usize,
        mut tile: impl FnMut(&mut Ui, Rect, usize),
    ) -> Range<usize> {
        let rows = count.div_ceil(self.columns);
        ui.scope(|ui| {
            let spacing = ui.spacing().item_spacing;
            ui.spacing_mut().item_spacing.y = GAP;
            let area = area.auto_shrink(false);
            let shown = area.show_rows(ui, self.height, rows, |ui, shown| {
                for row in shown.clone() {
                    ui.scope(|ui| {
                        ui.spacing_mut().item_spacing = spacing;
                        self.row(ui, row, count, &mut tile);
                    });
                }
                shown.start * self.columns..count.min(shown.end * self.columns)
            });
            shown.inner
        })
        .inner
    }

    /// Shows one row of them.
    fn row(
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
    let is_lit =
        response.is_some_and(|response| response.contains_pointer() || response.has_focus());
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

#[cfg(test)]
mod tests {
    use eframe::egui::{Context, Pos2, RawInput};

    use super::*;

    /// Which of ten thousand tiles are made, that far down.
    fn made(offset: f32) -> (Vec<usize>, Range<usize>) {
        let ctx = Context::default();
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000.0, 600.0))),
            ..RawInput::default()
        };
        let mut made = Vec::new();
        let mut shown = 0..0;
        let mut output = ctx.run_ui(input, |ui| {
            made.clear();
            let area = ScrollArea::vertical().vertical_scroll_offset(offset);
            let tiles = Tiles::new(ui, 400.0, 86.0);
            shown = tiles.scroll(ui, area, 10_000, |_, _, at| made.push(at));
        });
        output.textures_delta.clear();
        (made, shown)
    }

    #[test]
    fn only_tiles_in_sight_are_made() {
        let (top, shown) = made(0.0);
        assert_eq!(top, shown.collect::<Vec<_>>());
        assert_eq!(top[0], 0);
        assert!((12..=18).contains(&top.len()), "{top:?}");
        // A hundred rows down, of two tiles each.
        let (below, _) = made((86.0 + GAP) * 100.0);
        assert!(below.contains(&200) && !below.contains(&0), "{below:?}");
        assert!(below.len() <= 18, "{below:?}");
    }
}
