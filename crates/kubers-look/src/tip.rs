//! What is told about a thing while the pointer rests on it.

use eframe::egui::{Color32, FontId, Frame, Margin, Response, RichText, Stroke, Tooltip, Ui};

use crate::style;

/// The most room that a tip takes, after which it goes on below.
const WIDTH: f32 = 300.0;

/// Tells what something is or does, for as long as the pointer is on it. What
/// is off has one too, to say why.
pub trait Tip {
    /// Tells it in a few words.
    fn tip(&self, text: &str) -> &Self {
        self.tip_with(text, "")
    }

    /// As [`Tip::tip`], with the keys that do the same. There may be none.
    fn tip_with(&self, text: &str, keys: &str) -> &Self;
}

impl Tip for Response {
    fn tip_with(&self, text: &str, keys: &str) -> &Self {
        let content = |ui: &mut Ui| {
            ui.set_max_width(WIDTH);
            let text = RichText::new(text).size(13.0);
            if keys.is_empty() {
                ui.label(text);
                return;
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui.label(text);
                key(ui, keys);
            });
        };
        Tooltip::for_enabled(self).show(content);
        Tooltip::for_disabled(self).show(content);
        self
    }
}

/// Shows keys to press, as they are on a keyboard.
pub fn key(ui: &mut Ui, keys: &str) {
    Frame::new()
        .fill(style::BACKGROUND)
        .stroke(Stroke::new(1.0, style::LINE))
        .corner_radius(5)
        .inner_margin(Margin::symmetric(6, 1))
        .show(ui, |ui| {
            let font = FontId::new(11.5, style::strong());
            let text = RichText::new(keys).font(font).color(style::SOFT);
            ui.label(text.background_color(Color32::TRANSPARENT));
        });
}
