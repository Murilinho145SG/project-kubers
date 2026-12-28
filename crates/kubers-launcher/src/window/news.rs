//! What went right or wrong last, told below without pushing anything away.

use eframe::egui::{Align2, Area, Context, Id, Order, Rect, Sides, vec2};
use kubers_look::icon::Icon;
use kubers_look::style;

use super::Window;
use crate::Failure;

/// How long good news stay, in seconds.
const STAYS: f32 = 5.0;
/// How long they take to come and go.
const COMES: f32 = 0.2;
const WIDEST: f32 = 640.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Something that takes a while has begun.
    Working,
    Good,
    /// Stays until the player has read it.
    Bad,
}

struct News {
    text: String,
    kind: Kind,
    /// How long it still stays.
    left: f32,
}

/// What there is to tell. The last stays known while it fades away.
#[derive(Default)]
pub(super) struct Told {
    news: Option<News>,
    is_over: bool,
}

impl Told {
    pub(super) fn good(&mut self, text: String) {
        self.tell(text, Kind::Good);
    }

    pub(super) fn working(&mut self, text: String) {
        self.tell(text, Kind::Working);
    }

    fn tell(&mut self, text: String, kind: Kind) {
        let left = STAYS;
        self.news = Some(News { text, kind, left });
        self.is_over = false;
    }

    /// Lets it go, as it is no longer of use.
    pub(super) fn clear(&mut self) {
        self.is_over = true;
    }

    pub(super) fn is_bad(&self) -> bool {
        let news = self.news.as_ref().filter(|_| !self.is_over);
        news.is_some_and(|news| news.kind == Kind::Bad)
    }
}

impl Window {
    pub(super) fn fail(&mut self, failure: &Failure) {
        self.news.tell(self.words.failure(failure), Kind::Bad);
    }

    /// Shows it over the lower end of a part of the window.
    pub(super) fn tell_news(&mut self, ctx: &Context, within: Rect) {
        let is_told = self.news.news.is_some() && !self.news.is_over;
        let shown = ctx.animate_bool_with_time(Id::unique("news"), is_told, COMES);
        let Some(news) = &mut self.news.news else {
            return;
        };
        if shown == 0.0 && !is_told {
            self.news.news = None;
            return;
        }
        let (icon, color) = match news.kind {
            Kind::Working | Kind::Good => (Icon::Good, style::KUBERS),
            Kind::Bad => (Icon::Problem, style::WARNING),
        };
        let wide = WIDEST.min(within.width() - 56.0);
        let away = 22.0 - (1.0 - shown) * 16.0;
        let area = Area::new(Id::unique("news area"))
            .order(Order::Foreground)
            .pivot(Align2::CENTER_BOTTOM)
            .fixed_pos(within.center_bottom() - vec2(0.0, away));
        let told = area.show(ctx, |ui| {
            ui.multiply_opacity(shown);
            let ground = style::PANEL.blend(color.gamma_multiply(0.10));
            let frame = style::notice(color)
                .fill(ground)
                .shadow(ui.visuals().popup_shadow);
            frame.show(ui, |ui| {
                ui.set_width(wide - 34.0);
                let sides = Sides::new().shrink_left().wrap().height(34.0);
                let left = |ui: &mut eframe::egui::Ui| {
                    if news.kind == Kind::Working {
                        ui.spinner();
                    } else {
                        ui.add(icon.image(18.0, color));
                    }
                    ui.label(&news.text);
                };
                let right = |ui: &mut eframe::egui::Ui| ui.button(self.labels.close).clicked();
                sides.show(ui, left, right).1
            })
        });
        let is_read = told.inner.inner;
        // Nobody loses what they are just reading.
        if news.kind == Kind::Good && is_told && !told.response.contains_pointer() {
            news.left -= ctx.input(|input| input.stable_dt.min(0.1));
            ctx.request_repaint();
        }
        if is_read || news.left <= 0.0 {
            self.news.clear();
        }
    }
}
