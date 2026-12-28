//! How things come and go: a little, and quickly enough to wait for nobody.

use eframe::egui::emath::TSTransform;
use eframe::egui::emath::easing::cubic_out;
use eframe::egui::{Context, Rect, Shape, Ui, vec2};
use kubers_look::style;

/// How long a screen takes to come, in seconds, and from how far below.
const COMES: f64 = 0.18;
const RISE: f32 = 12.0;
/// How long a place that waits for something takes to dim and light up.
const PULSE: f64 = 1.4;

/// A screen on its way in.
#[derive(Default)]
pub(super) struct Entrance {
    began: Option<f64>,
}

impl Entrance {
    pub(super) fn begin(&mut self, ctx: &Context) {
        self.began = Some(ctx.input(|input| input.time));
    }

    /// Has it stand where it belongs at once.
    pub(super) fn skip(&mut self) {
        self.began = None;
    }

    /// Shows the screen as far as it has come. Clicks find everything where it
    /// is going to be.
    pub(super) fn show(&mut self, ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
        let now = ui.input(|input| input.time);
        let part = self.began.map_or(1.0, |began| (now - began) / COMES);
        if part >= 1.0 {
            self.began = None;
            content(ui);
            return;
        }
        #[expect(clippy::cast_possible_truncation, reason = "it is a part of one")]
        let part = cubic_out(part.max(0.0) as f32);
        ui.ctx().request_repaint();
        let below = TSTransform::from_translation(vec2(0.0, (1.0 - part) * RISE));
        ui.with_visual_transform(below, |ui| {
            ui.multiply_opacity(part);
            content(ui);
        });
    }
}

/// How bright a place is now that waits for something, as a part of one.
pub(super) fn pulse(ui: &Ui) -> f32 {
    ui.ctx().request_repaint();
    let beat = ui.input(|input| input.time % PULSE) / PULSE;
    #[expect(clippy::cast_possible_truncation, reason = "it is a part of one")]
    let beat = (beat * std::f64::consts::TAU).sin() as f32;
    0.75 + 0.25 * beat
}

/// Paints what marks the chosen line of a list. It slides from one to the
/// next, and is painted into a shape that was left below them.
pub(super) fn mark(ui: &Ui, below: eframe::egui::layers::ShapeIdx, chosen: Option<Rect>) {
    let id = ui.scope_id().with("mark");
    let ctx = ui.ctx();
    let shown = ctx.animate_bool_with_time(id, chosen.is_some(), 0.15);
    let last = ctx.data(|data| data.get_temp::<Rect>(id));
    let Some(rect) = chosen.or(last) else {
        return;
    };
    ctx.data_mut(|data| data.insert_temp(id, rect));
    // One that was not there comes where it belongs, not from elsewhere.
    let time = if shown > 0.0 { 0.16 } else { 0.0 };
    let top = ctx.animate_value_with_time(id.with("top"), rect.top(), time);
    let rect = Rect::from_min_size(rect.min, rect.size()).translate(vec2(0.0, top - rect.top()));
    let color = style::RAISED.gamma_multiply(shown);
    ui.painter()
        .set(below, Shape::rect_filled(rect, 10.0, color));
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Pos2, RawInput};

    use super::*;

    /// Whether a screen is still coming, that long after it began to.
    fn is_coming(after: f64) -> bool {
        let ctx = Context::default();
        let mut entrance = Entrance::default();
        let mut shown = 0;
        for time in [1.0, 1.0 + after] {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(100.0, 100.0))),
                time: Some(time),
                ..RawInput::default()
            };
            shown = 0;
            let mut output = ctx.run_ui(input, |ui| {
                if time <= 1.0 {
                    entrance.begin(ui.ctx());
                }
                entrance.show(ui, |_| shown += 1);
            });
            output.textures_delta.clear();
        }
        assert!(shown > 0, "it is shown all the while");
        entrance.began.is_some()
    }

    #[test]
    fn screens_are_there_at_once_and_soon_stand_still() {
        assert!(is_coming(0.05));
        assert!(!is_coming(0.5));
    }
}
