//! The colors, letters and small parts that windows are made of.

use std::sync::Arc;

use eframe::egui::{
    Button, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame,
    Label, Margin, Mesh, Painter, Rect, Response, RichText, Sense, Shadow, Stroke, StrokeKind,
    TextStyle, Ui, Vec2, Visuals, vec2,
};

use crate::icon::Icon;

/// The menu beside a screen.
pub const MENU: Color32 = Color32::from_rgb(0x10, 0x16, 0x1e);
/// Behind everything.
pub const BACKGROUND: Color32 = Color32::from_rgb(0x0c, 0x11, 0x17);
/// Behind what stands on its own.
pub const PANEL: Color32 = Color32::from_rgb(0x17, 0x1e, 0x27);
/// Behind what the pointer is on, or what is chosen.
pub const RAISED: Color32 = Color32::from_rgb(0x21, 0x2b, 0x36);
/// Around things, and in what is off.
pub const LINE: Color32 = Color32::from_rgb(0x2c, 0x37, 0x43);
/// What is read first.
pub const TEXT: Color32 = Color32::from_rgb(0xee, 0xf2, 0xf5);
/// What is read second.
pub const SOFT: Color32 = Color32::from_rgb(0xa9, 0xb6, 0xc2);
/// kubers' own, for what matters most.
pub const KUBERS: Color32 = Color32::from_rgb(0x4f, 0xe0, 0xd1);
/// kubers' own, dark enough for words to stand on.
pub const DEEP: Color32 = Color32::from_rgb(0x1d, 0x5a, 0x58);
/// What the player has to know about.
pub const WARNING: Color32 = Color32::from_rgb(0xf2, 0x88, 0x4a);

const MEDIUM: &[u8] = include_bytes!("../fonts/Poppins-Medium.ttf");
const SEMI_BOLD: &[u8] = include_bytes!("../fonts/Poppins-SemiBold.ttf");

/// Gives a window the letters and colors.
pub fn apply(ctx: &Context) {
    egui_extras::install_image_loaders(ctx);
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
            // Of sliders and boxes to tick, which stand on panels.
            widget.bg_fill = LINE;
            widget.bg_stroke = Stroke::new(1.0, line);
            widget.corner_radius = CornerRadius::same(8);
            widget.expansion = 0.0;
        }
        // What opens over the rest: lists, menus and tips.
        style.visuals.menu_corner_radius = CornerRadius::same(10);
        style.visuals.popup_shadow = Shadow {
            offset: [0, 6],
            blur: 18,
            spread: 0,
            color: Color32::from_black_alpha(110),
        };
        style.spacing.menu_margin = Margin::same(6);
        style.interaction.tooltip_delay = 0.35;
        style.spacing.button_padding = vec2(14.0, 7.0);
        style.spacing.item_spacing = vec2(10.0, 8.0);
        for text in [TextStyle::Body, TextStyle::Button] {
            style.text_styles.insert(text, FontId::proportional(14.0));
        }
    });
}

/// The letters of headings.
#[must_use]
pub fn strong() -> FontFamily {
    FontFamily::Name("strong".into())
}

/// Text that heads other text.
#[must_use]
pub fn heading(text: &str, size: f32) -> RichText {
    RichText::new(text).font(FontId::new(size, strong()))
}

/// Text that is read second.
pub fn soft(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).size(size).color(SOFT)
}

/// The button for what most players come to do.
pub fn main_button(text: &str) -> Button<'_> {
    let text = heading(text, 14.0).color(BACKGROUND);
    Button::new(text).fill(KUBERS).stroke(Stroke::NONE)
}

/// As [`main_button`], with an icon.
pub fn main_action(icon: Icon, text: &str) -> Button<'_> {
    let text = heading(text, 14.0).color(BACKGROUND);
    let button = Button::image_and_text(icon.image(16.0, BACKGROUND), text);
    button.fill(KUBERS).stroke(Stroke::NONE)
}

/// A button for all else, with an icon.
pub fn action(icon: Icon, text: &str) -> Button<'_> {
    Button::image_and_text(icon.image(16.0, SOFT), text)
}

/// A few words about something, that stay readable on a picture.
pub fn chip(ui: &mut Ui, icon: Icon, text: &str) {
    Frame::new()
        .fill(BACKGROUND.gamma_multiply(0.72))
        .corner_radius(8)
        .inner_margin(Margin::symmetric(10, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                ui.set_min_height(20.0);
                ui.add(icon.image(15.0, KUBERS));
                ui.add(Label::new(RichText::new(text).size(13.0)).selectable(false));
            });
        });
}

/// Fills a place with colors that go over into each other from top to bottom.
pub fn fade(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = Mesh::default();
    for (corner, color) in [
        (rect.left_top(), top),
        (rect.right_top(), top),
        (rect.right_bottom(), bottom),
        (rect.left_bottom(), bottom),
    ] {
        mesh.colored_vertex(corner, color);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(mesh);
}

/// Rounds the corners of what is painted already, by painting what is around
/// it over them.
pub fn round_off(painter: &Painter, rect: Rect, radius: u8, around: Color32) {
    let line = Stroke::new(f32::from(radius), around);
    let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    painter.rect_stroke(rect, radius, line, StrokeKind::Outside);
}

/// A thing among others.
pub fn card() -> Frame {
    Frame::new()
        .fill(PANEL)
        .corner_radius(12)
        .inner_margin(Margin::symmetric(16, 12))
}

/// A line that tells the player something, with a color that says how
/// serious it is.
pub fn notice(color: Color32) -> Frame {
    card()
        .fill(color.gamma_multiply(0.10))
        .stroke(Stroke::new(1.0, color.gamma_multiply(0.55)))
}

/// A switch, moved to where it is now over a moment.
pub fn switch(ui: &mut Ui, is_on: bool) -> Response {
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
