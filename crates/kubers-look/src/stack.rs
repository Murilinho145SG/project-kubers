//! kubers' logo, drawn out of the layers that a game really gets: orange for
//! `NeoForge`, sand for Fabric, and kubers on top of them.

use eframe::egui::{Color32, Painter, Rect, Sense, Shape, Stroke, Ui, Vec2, vec2};
use kubers_core::{Help, Loader};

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
/// How far each layer comes down when kubers opens.
const DROP: f32 = 110.0;
/// How many times to look at each point of a picture, across and down.
const LOOKS: u16 = 4;

/// Draws the logo as it is.
pub fn logo(ui: &mut Ui, size: f32) {
    draw(ui, size, &[NEOFORGE, FABRIC], 1.0);
}

/// Draws the layers of an instance. That of kubers comes down on them when it
/// is turned on.
pub fn layers(ui: &mut Ui, size: f32, help: Option<Help>, has_kubers: bool) {
    let id = ui.next_auto_id();
    let landed = ui.ctx().animate_bool_with_time(id, has_kubers, 0.28);
    draw(ui, size, below(help), landed);
}

/// What is under kubers in a game.
fn below(help: Option<Help>) -> &'static [Sides] {
    match help {
        Some(Help::LoadsAll | Help::LoadsEither) => &[NEOFORGE, FABRIC],
        Some(Help::LoadsFabric | Help::Assists(Loader::Fabric)) => &[FABRIC],
        Some(Help::Assists(Loader::NeoForge)) => &[NEOFORGE],
        _ => &[MINECRAFT],
    }
}

/// Paints the layers of an instance as a strip, from kubers' down.
pub fn strata(ui: &Ui, rect: Rect, help: Help) {
    let below = below(Some(help)).iter().rev();
    let has_kubers = help != Help::Nothing;
    let layers = has_kubers.then_some(&KUBERS).into_iter().chain(below);
    let colors: Vec<Color32> = layers.map(|[_, side, _]| *side).collect();
    let mut left = rect;
    for (at, color) in colors.iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "there are three at most")]
        let width = left.width() / (colors.len() - at) as f32;
        let (layer, right) = left.split_left_right_at_x(left.left() + width);
        ui.painter().rect_filled(layer, 0.0, *color);
        left = right;
    }
}

/// Draws the logo while its layers come down, the lowest first. For each it is
/// told how much of its way it has done.
pub fn falling(painter: &Painter, rect: Rect, landed: [f32; 3]) {
    let mut top = LOWEST;
    for (sides, landed) in [NEOFORGE, FABRIC, KUBERS].iter().zip(landed) {
        // They get faster as they fall.
        let left = 1.0 - landed * landed;
        layer(painter, rect, *sides, top - DROP * left, landed.min(1.0));
        top -= STEP;
    }
}

/// The logo as a picture, `side` points wide and high: red, green, blue and
/// opacity of each.
#[must_use]
pub fn picture(side: u16) -> Vec<u8> {
    let layers = [
        (KUBERS, LOWEST - 2.0 * STEP),
        (FABRIC, LOWEST - STEP),
        (NEOFORGE, LOWEST),
    ];
    let color_at = |at: Vec2| {
        layers.iter().find_map(|(sides, top)| {
            let mut faces = faces(*top).into_iter().zip(sides);
            faces.find_map(|(face, color)| is_inside(&face, at).then_some(*color))
        })
    };
    let scale = SIZE / f32::from(side);
    let mut picture = Vec::with_capacity(usize::from(side).pow(2) * 4);
    for y in 0..side {
        for x in 0..side {
            // Several looks at each point make its edges smooth.
            let mut sum = [0_u16; 3];
            let mut hits = 0_u16;
            for look in 0..LOOKS * LOOKS {
                let within = vec2(f32::from(look % LOOKS), f32::from(look / LOOKS));
                let within = (within + Vec2::splat(0.5)) / f32::from(LOOKS);
                let at = (vec2(f32::from(x), f32::from(y)) + within) * scale;
                if let Some(color) = color_at(at) {
                    hits += 1;
                    for (sum, part) in sum.iter_mut().zip(color.to_array()) {
                        *sum += u16::from(part);
                    }
                }
            }
            let part = |sum: u16| u8::try_from(sum / hits.max(1)).unwrap_or(u8::MAX);
            picture.extend(sum.map(part));
            picture.push(u8::try_from(hits * 255 / (LOOKS * LOOKS)).unwrap_or(u8::MAX));
        }
    }
    picture
}

/// Whether a point is within a face, whose corners go around clockwise or
/// the other way.
fn is_inside(face: &[Vec2; 4], at: Vec2) -> bool {
    let sides = [0, 1, 2, 3].map(|corner| {
        let (from, to) = (face[corner], face[(corner + 1) % 4]);
        let (along, off) = (to - from, at - from);
        along.x * off.y - along.y * off.x
    });
    sides.iter().all(|side| *side >= 0.0) || sides.iter().all(|side| *side <= 0.0)
}

fn draw(ui: &mut Ui, size: f32, below: &[Sides], landed: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let mut top = LOWEST;
    for sides in below {
        layer(ui.painter(), rect, *sides, top, 1.0);
        top -= STEP;
    }
    if landed > 0.0 {
        // It slows down as it lands.
        let left = (1.0 - landed).powi(2);
        layer(ui.painter(), rect, KUBERS, top - FALL * left, landed);
    }
}

fn layer(painter: &Painter, rect: Rect, sides: Sides, top: f32, opacity: f32) {
    let scale = rect.width() / SIZE;
    for (face, color) in faces(top).into_iter().zip(sides) {
        let points = face.map(|corner| rect.min + corner * scale).to_vec();
        let color = color.gamma_multiply(opacity);
        painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
    }
}

/// The corners of a layer's top, left and right side, in the logo's measures.
fn faces(top: f32) -> [[Vec2; 4]; 3] {
    let at = |x: f32, y: f32| vec2(x, top + y);
    let (back, middle) = (at(64.0, 0.0), at(64.0, 52.0));
    let (left, right) = (at(12.0, 26.0), at(116.0, 26.0));
    let (low_left, low_middle, low_right) = (at(12.0, 40.0), at(64.0, 66.0), at(116.0, 40.0));
    [
        [back, right, middle, left],
        [left, middle, low_middle, low_left],
        [right, middle, low_middle, low_right],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_has_kubers_on_top_and_nothing_around() {
        let picture = picture(64);
        let at = |x: usize, y: usize| &picture[(y * 64 + x) * 4..][..4];
        assert_eq!(picture.len(), 64 * 64 * 4);
        assert_eq!(at(0, 0)[3], 0);
        assert_eq!(at(32, 16), KUBERS[0].to_array());
        assert_eq!(at(20, 52), NEOFORGE[1].to_array());
    }
}
