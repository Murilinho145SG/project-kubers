//! What is seen while kubers opens: the layers of its logo land on each other,
//! then the logo moves to its place in the menu and the window appears.

use eframe::egui::{
    Align2, Context, FontId, Id, LayerId, Order, Rect, Vec2, emath::remap_clamp, pos2, vec2,
};
use kubers_look::{stack, style};

/// How long it takes a layer to land, and how long after the one below it
/// starts.
const FALL: f32 = 0.32;
const NEXT: f32 = 0.18;
/// When the logo starts to leave, and when it has arrived.
const LEAVES: f32 = 1.1;
const OVER: f32 = 1.45;
/// One slow picture, as the first ones are, must not skip half of it.
const LONGEST_STEP: f32 = 1.0 / 30.0;
const SIZE: f32 = 168.0;

/// Where the menu has the logo.
const PLACE: Rect = Rect {
    min: pos2(14.0, 22.0),
    max: pos2(52.0, 60.0),
};

/// How long to wait for word of a new version.
const PATIENCE: f32 = 3.0;

/// What holds up the launcher while it opens.
pub(crate) enum Opening<'a> {
    /// Whether there is a new version is not known yet.
    Looking,
    /// It is being downloaded or installed.
    Updating {
        text: &'a str,
        part: f32,
        can_skip: bool,
    },
}

#[derive(Default)]
pub(crate) struct Splash {
    seconds: f32,
    waited: f32,
}

impl Splash {
    pub(crate) fn is_over(&self) -> bool {
        self.seconds >= OVER
    }

    /// How much of the window behind it is to be seen.
    pub(crate) fn reveals(&self) -> f32 {
        remap_clamp(self.seconds, LEAVES..=OVER, 0.0..=1.0)
    }

    /// Paints it, and holds it for as long as there is news of a new version.
    /// Tells whether the player wants to go on without.
    pub(crate) fn paint(&mut self, ctx: &Context, news: Option<&Opening<'_>>) -> bool {
        let (step, is_skipped) = ctx.input(|input| {
            let is_skipped = input.pointer.any_pressed() || !input.keys_down.is_empty();
            (input.unstable_dt.min(LONGEST_STEP), is_skipped)
        });
        self.seconds += step;
        let is_held = match news {
            Some(Opening::Looking) => {
                self.waited += step;
                self.waited < PATIENCE && !is_skipped
            }
            Some(Opening::Updating { .. }) => true,
            None => false,
        };
        if is_held {
            self.seconds = self.seconds.min(LEAVES);
        } else if is_skipped {
            self.seconds = self.seconds.max(LEAVES);
        }
        if self.is_over() {
            return false;
        }
        let window = ctx.viewport_rect();
        let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("splash")));
        let middle = Rect::from_center_size(window.center() - vec2(0.0, 24.0), Vec2::splat(SIZE));
        // It speeds up and slows down again on its way.
        let way = self.reveals();
        let way = way * way * (3.0 - 2.0 * way);
        let place = PLACE.translate(window.min.to_vec2());
        let landed = [0.0, 1.0, 2.0].map(|below| {
            let start = 0.08 + NEXT * below;
            remap_clamp(self.seconds, start..=start + FALL, 0.0..=1.0)
        });
        stack::falling(&painter, middle.lerp_towards(&place, way), landed);

        let name = remap_clamp(self.seconds, 0.6..=0.85, 0.0..=1.0) * (1.0 - way * 5.0).max(0.0);
        painter.text(
            middle.center_bottom() + vec2(0.0, 14.0),
            Align2::CENTER_TOP,
            "kubers",
            FontId::new(34.0, style::strong()),
            style::TEXT.gamma_multiply(name),
        );
        if let Some(Opening::Updating { text, part, .. }) = news {
            let line =
                Rect::from_center_size(middle.center_bottom() + vec2(0.0, 118.0), vec2(260.0, 6.0));
            painter.text(
                line.center_top() - vec2(0.0, 12.0),
                Align2::CENTER_BOTTOM,
                text,
                FontId::proportional(14.0),
                style::SOFT,
            );
            painter.rect_filled(line, 3.0, style::RAISED);
            let id = Id::unique("splash part");
            let part = ctx.animate_value_with_time(id, *part, 0.3);
            let (done, _) = line.split_left_right_at_fraction(part);
            painter.rect_filled(done, 3.0, style::KUBERS);
        }
        ctx.request_repaint();
        // It may take long, and nobody has to wait for it.
        is_skipped && matches!(news, Some(Opening::Updating { can_skip: true, .. }))
    }
}
