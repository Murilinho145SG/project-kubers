//! kubers' logo, drawn out of the layers that a game really gets: orange for
//! `NeoForge`, sand for Fabric, and kubers on top of them.

use eframe::egui::{Color32, Rect, Sense, Shape, Stroke, Ui, Vec2, vec2};
use kubers_core::Loader;

use crate::Help;

/// The top, left and right side of a layer.
type Sides = [Color32; 3];

const NEOFORGE: Sides = [
    Color32::from_rgb(0xf5, 0x9a, 0x5e),
    Color32::from_rgb(0xe0, 0x70, 0x2f),
    Color32::from_rgb(0xb9, 0x53, 0x1b),
];
const FABRIC: Sides = [
    Color32::from_rgb(0xf3, 0xe7, 0xcb),
    Color32::from_rgb(0xdc, 0xc9, 0x9d),
    Color32::from_rgb(0xb7, 0xa2, 0x74),
];
const KUBERS: Sides = [
    Color32::from_rgb(0x7d, 0xf3, 0xe6),
    Color32::from_rgb(0x35, 0xcd, 0xbd),
    Color32::from_rgb(0x1c, 0x9b, 0x8f),
];

/// The game alone, without anything that loads mods.
const MINECRAFT: Sides = [
    Color32::from_rgb(0x4a, 0x57, 0x65),
    Color32::from_rgb(0x38, 0x43, 0x4f),
    Color32::from_rgb(0x2a, 0x33, 0x3d),
];

/// The logo's own measures: how wide and high it is, where its lowest layer
/// is, and how far above it the next one.
const SIZE: f32 = 128.0;
const LOWEST: f32 = 54.0;
const STEP: f32 = 23.0;

/// How far kubers' layer comes down.
const FALL: f32 = 26.0;

/// Draws the logo as it is.
pub(super) fn logo(ui: &mut Ui, size: f32) {
    draw(ui, size, &[NEOFORGE, FABRIC], 1.0);
}

/// Draws the layers of an instance. That of kubers comes down on them when it
/// is turned on.
pub(super) fn layers(ui: &mut Ui, size: f32, help: Option<Help>, has_kubers: bool) {
    let id = ui.next_auto_id();
    let landed = ui.ctx().animate_bool_with_time(id, has_kubers, 0.28);
    let below: &[Sides] = match help {
        Some(Help::LoadsAll | Help::LoadsEither) => &[NEOFORGE, FABRIC],
        Some(Help::LoadsFabric | Help::Assists(Loader::Fabric)) => &[FABRIC],
        Some(Help::Assists(Loader::NeoForge)) => &[NEOFORGE],
        _ => &[MINECRAFT],
    };
    draw(ui, size, below, landed);
}

fn draw(ui: &mut Ui, size: f32, below: &[Sides], landed: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let mut top = LOWEST;
    for sides in below {
        layer(ui, rect, *sides, top, 1.0);
        top -= STEP;
    }
    if landed > 0.0 {
        // It slows down as it lands.
        let left = (1.0 - landed).powi(2);
        layer(ui, rect, KUBERS, top - FALL * left, landed);
    }
}

fn layer(ui: &Ui, rect: Rect, sides: Sides, top: f32, opacity: f32) {
    let scale = rect.width() / SIZE;
    let at = |x: f32, y: f32| rect.min + vec2(x, top + y) * scale;
    let shapes = [
        [
            at(64.0, 0.0),
            at(116.0, 26.0),
            at(64.0, 52.0),
            at(12.0, 26.0),
        ],
        [
            at(12.0, 26.0),
            at(64.0, 52.0),
            at(64.0, 66.0),
            at(12.0, 40.0),
        ],
        [
            at(116.0, 26.0),
            at(64.0, 52.0),
            at(64.0, 66.0),
            at(116.0, 40.0),
        ],
    ];
    for (points, color) in shapes.into_iter().zip(sides) {
        let color = color.gamma_multiply(opacity);
        ui.painter()
            .add(Shape::convex_polygon(points.to_vec(), color, Stroke::NONE));
    }
}
