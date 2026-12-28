//! What can be done with a thing, listed where the player clicks on it with
//! the right button.

use eframe::egui::{Align2, Color32, FontId, Id, Rect, Response, Sense, TextStyle, Ui, pos2, vec2};

use crate::icon::Icon;
use crate::style;

const WIDTH: f32 = 236.0;
const HEIGHT: f32 = 34.0;
const EDGE: f32 = 10.0;

/// One menu being shown.
pub struct Menu<'a> {
    ui: &'a mut Ui,
    count: usize,
}

/// Has a thing open a menu, which `content` fills. That is called only while
/// it is open. Any entry closes it.
pub fn on(response: &Response, content: impl FnOnce(&mut Menu<'_>)) {
    response.context_menu(|ui| {
        ui.set_width(WIDTH);
        ui.spacing_mut().item_spacing.y = 2.0;
        content(&mut Menu { ui, count: 0 });
    });
}

impl Menu<'_> {
    /// Offers something. Tells whether the player wants it.
    #[must_use]
    pub fn offers(&mut self, icon: Icon, text: &str) -> bool {
        self.entry(icon, text, "", style::TEXT, true)
    }

    /// As [`Menu::offers`], with the keys that do the same.
    #[must_use]
    pub fn offers_with(&mut self, icon: Icon, text: &str, keys: &str) -> bool {
        self.entry(icon, text, keys, style::TEXT, true)
    }

    /// As [`Menu::offers`], for what cannot be done at any time.
    #[must_use]
    pub fn offers_if(&mut self, can: bool, icon: Icon, text: &str) -> bool {
        self.entry(icon, text, "", style::TEXT, can)
    }

    /// As [`Menu::offers_if`], for what takes something away.
    #[must_use]
    pub fn warns_if(&mut self, can: bool, icon: Icon, text: &str) -> bool {
        self.entry(icon, text, "", style::WARNING, can)
    }

    /// Sets what follows apart.
    pub fn part(&mut self) {
        let (rect, _) = self
            .ui
            .allocate_exact_size(vec2(WIDTH, 7.0), Sense::hover());
        let line = Rect::from_center_size(rect.center(), vec2(WIDTH - 2.0 * EDGE, 1.0));
        self.ui.painter().rect_filled(line, 0.0, style::LINE);
    }

    fn entry(&mut self, icon: Icon, text: &str, keys: &str, color: Color32, can: bool) -> bool {
        self.count += 1;
        let sense = if can { Sense::click() } else { Sense::hover() };
        let (rect, _) = self
            .ui
            .allocate_exact_size(vec2(WIDTH, HEIGHT), Sense::hover());
        let id: Id = self.ui.scope_id().with(("entry", self.count));
        let response = self.ui.interact(rect, id, sense);
        let is_lit = can && (response.hovered() || response.has_focus());
        let lit = self.ui.ctx().animate_bool_with_time(id, is_lit, 0.08);
        let painter = self.ui.painter();
        let ground = if color == style::WARNING {
            style::WARNING.gamma_multiply(0.16 * lit)
        } else {
            style::LINE.gamma_multiply(lit)
        };
        painter.rect_filled(rect, 7.0, ground);
        let strength = if can { 1.0 } else { 0.4 };
        let tint = if color == style::WARNING {
            color
        } else {
            style::SOFT.lerp_to_gamma(style::KUBERS, lit)
        };
        let place = Rect::from_center_size(
            pos2(rect.left() + EDGE + 8.0, rect.center().y),
            vec2(16.0, 16.0),
        );
        icon.image(16.0, tint.gamma_multiply(strength))
            .paint_at(self.ui, place);
        let font = TextStyle::Body.resolve(self.ui.style());
        let at = pos2(place.right() + 11.0, rect.center().y);
        let color = color.gamma_multiply(strength);
        let painter = self.ui.painter();
        painter.text(at, Align2::LEFT_CENTER, text, font, color);
        let at = pos2(rect.right() - EDGE, rect.center().y);
        let font = FontId::proportional(12.0);
        painter.text(at, Align2::RIGHT_CENTER, keys, font, style::SOFT);
        let is_wanted = response.clicked();
        if is_wanted {
            self.ui.close();
        }
        is_wanted
    }
}

impl std::fmt::Debug for Menu<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Menu")
            .field("count", &self.count)
            .finish_non_exhaustive()
    }
}
