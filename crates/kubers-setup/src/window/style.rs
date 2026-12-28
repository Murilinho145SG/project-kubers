//! The colors, letters and small parts that the window is made of.

use std::sync::Arc;

use eframe::egui::{
    Button, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame,
    Margin, Response, RichText, Sense, Stroke, StrokeKind, TextStyle, Ui, Vec2, Visuals, vec2,
};

pub(super) const BACKGROUND: Color32 = Color32::from_rgb(0x0c, 0x11, 0x17);
pub(super) const PANEL: Color32 = Color32::from_rgb(0x17, 0x1e, 0x27);
const LINE: Color32 = Color32::from_rgb(0x2c, 0x37, 0x43);
const TEXT: Color32 = Color32::from_rgb(0xee, 0xf2, 0xf5);
pub(super) const SOFT: Color32 = Color32::from_rgb(0xa9, 0xb6, 0xc2);
pub(super) const KUBERS: Color32 = Color32::from_rgb(0x4f, 0xe0, 0xd1);
pub(super) const WARNING: Color32 = Color32::from_rgb(0xf2, 0x88, 0x4a);

const MEDIUM: &[u8] = include_bytes!("../../fonts/Poppins-Medium.ttf");
const SEMI_BOLD: &[u8] = include_bytes!("../../fonts/Poppins-SemiBold.ttf");

pub(super) fn apply(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    // Those that come with egui have the letters that Poppins lacks.
    let others = fonts.families[&FontFamily::Proportional].clone();
    for (family, bytes) in [(FontFamily::Proportional, MEDIUM), (strong(), SEMI_BOLD)] {
        let name = format!("poppins {family}");
        fonts
            .font_data
            .insert(name.clone(), Arc::new(FontData::from_static(bytes)));
        let all = std::iter::once(name).chain(others.clone()).collect();
        fonts.families.insert(family, all);
    }
    ctx.set_fonts(fonts);

    ctx.all_styles_mut(|style| {
        style.visuals = Visuals::dark();
        style.visuals.panel_fill = BACKGROUND;
        style.visuals.window_fill = PANEL;
        style.visuals.window_stroke = Stroke::new(1.0, LINE);
        style.visuals.extreme_bg_color = BACKGROUND;
        style.visuals.override_text_color = Some(TEXT);
        style.visuals.selection.bg_fill = KUBERS.gamma_multiply(0.35);
        style.visuals.selection.stroke = Stroke::new(1.5, KUBERS);
        let widgets = &mut style.visuals.widgets;
        for (widget, fill, line) in [
            (&mut widgets.inactive, PANEL, LINE),
            (&mut widgets.hovered, LINE, SOFT),
            (&mut widgets.active, LINE, KUBERS),
        ] {
            widget.weak_bg_fill = fill;
            widget.bg_fill = fill;
            widget.bg_stroke = Stroke::new(1.0, line);
            widget.corner_radius = CornerRadius::same(8);
            widget.expansion = 0.0;
        }
        style.spacing.button_padding = vec2(14.0, 7.0);
        style.spacing.item_spacing = vec2(10.0, 8.0);
        for text in [TextStyle::Body, TextStyle::Button] {
            style.text_styles.insert(text, FontId::proportional(14.0));
        }
    });
}

fn strong() -> FontFamily {
    FontFamily::Name("strong".into())
}

pub(super) fn heading(text: &str, size: f32) -> RichText {
    RichText::new(text).font(FontId::new(size, strong()))
}

/// The button for what most players come to do.
pub(super) fn main_button(text: &str) -> Button<'_> {
    let text = heading(text, 14.0).color(BACKGROUND);
    Button::new(text).fill(KUBERS).stroke(Stroke::NONE)
}

pub(super) fn card() -> Frame {
    Frame::new()
        .fill(PANEL)
        .corner_radius(12)
        .inner_margin(Margin::symmetric(16, 12))
}

/// A line that tells the player something, with a color that says how
/// serious it is.
pub(super) fn notice(color: Color32) -> Frame {
    card()
        .fill(color.gamma_multiply(0.10))
        .stroke(Stroke::new(1.0, color.gamma_multiply(0.55)))
}

/// A switch, moved to where it is now over a moment.
pub(super) fn switch(ui: &mut Ui, is_on: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(46.0, 26.0), Sense::click());
    let at = ui.ctx().animate_bool(response.id, is_on);
    let is_enabled = ui.is_enabled();
    let track = LINE.lerp_to_gamma(KUBERS, at);
    let track = track.gamma_multiply(if is_enabled { 1.0 } else { 0.45 });
    let radius = rect.height() / 2.0;
    ui.painter().rect_filled(rect, radius, track);
    let line = if response.has_focus() {
        TEXT
    } else if response.hovered() {
        SOFT
    } else {
        Color32::TRANSPARENT
    };
    let stroke = Stroke::new(2.0, line);
    ui.painter()
        .rect_stroke(rect.expand(2.0), radius + 2.0, stroke, StrokeKind::Middle);
    let x = rect.left() + radius + at * (rect.width() - 2.0 * radius);
    let knob = SOFT.lerp_to_gamma(BACKGROUND, at);
    ui.painter()
        .circle_filled(eframe::egui::pos2(x, rect.center().y), radius - 5.0, knob);
    response
}
