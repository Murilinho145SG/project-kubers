//! What kubers paints itself, out of blocks: a landscape for instances that
//! have no picture yet, and a face for each account. A name always gets the
//! same ones.

use eframe::egui::{Color32, Painter, Rect, Vec2, pos2, vec2};
use kubers_look::style;

/// A time and place: the sky from top to bottom, the hills from far to near,
/// what grows on the nearest, and its trees.
struct Place {
    sky: [u32; 2],
    hills: [u32; 3],
    grass: u32,
    leaves: u32,
    has_stars: bool,
}

const PLACES: [Place; 6] = [
    // A clear morning.
    Place {
        sky: [0x1d_6f86, 0x8f_d9cf],
        hills: [0x5f_b3ae, 0x35_8a7c, 0x4a_3a2c],
        grass: 0x4f_b36a,
        leaves: 0x2f_8a54,
        has_stars: false,
    },
    // The sun going down.
    Place {
        sky: [0x4a_2b55, 0xf2_9a63],
        hills: [0xa8_5560, 0x6d_3a55, 0x32_2438],
        grass: 0x8a_5a3f,
        leaves: 0x54_2f48,
        has_stars: false,
    },
    // Night.
    Place {
        sky: [0x0c_1330, 0x2f_4a80],
        hills: [0x28_3f6e, 0x1b_2c52, 0x14_1c30],
        grass: 0x2c_5a5e,
        leaves: 0x1c_4048,
        has_stars: true,
    },
    // A desert.
    Place {
        sky: [0x3b_7f9a, 0xf3_dfae],
        hills: [0xd9_b06f, 0xb8_8248, 0x8a_5a30],
        grass: 0xe3_c07c,
        leaves: 0x4d_7a45,
        has_stars: false,
    },
    // Snow, before the day begins.
    Place {
        sky: [0x24_2f5c, 0xa9_a4d6],
        hills: [0x7f_87bd, 0x55_6096, 0x39_4160],
        grass: 0xe4_ecf7,
        leaves: 0x3f_6a72,
        has_stars: true,
    },
    // Where it is warm and wet.
    Place {
        sky: [0x14_4a4a, 0x6f_c79a],
        hills: [0x3f_8f70, 0x25_6650, 0x2a_2a22],
        grass: 0x3f_9a4f,
        leaves: 0x1f_6b3c,
        has_stars: false,
    },
];

fn color(rgb: u32) -> Color32 {
    let [_, red, green, blue] = rgb.to_be_bytes();
    Color32::from_rgb(red, green, blue)
}

/// Numbers without a pattern, but the same ones each time.
fn mix(seed: u32, at: u32) -> u32 {
    let mixed = (seed ^ at.wrapping_mul(0x9e37_79b9)).wrapping_mul(0x85eb_ca6b);
    let mixed = (mixed ^ (mixed >> 13)).wrapping_mul(0xc2b2_ae35);
    mixed ^ (mixed >> 16)
}

fn seed(name: &str) -> u32 {
    let sum = |sum: u32, byte: u8| (sum ^ u32::from(byte)).wrapping_mul(0x0100_0193);
    mix(name.bytes().fold(0x811c_9dc5, sum), 0)
}

/// Paints hills made of blocks, some way off or near, with trees and a sky.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a picture has a few hundred blocks"
)]
pub(crate) fn landscape(painter: &Painter, rect: Rect, name: &str) {
    let seed = seed(name);
    let place = &PLACES[seed as usize % PLACES.len()];
    let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    let size = (rect.height() / 22.0).clamp(2.0, 18.0);
    let columns = (rect.width() / size).ceil() as u32;
    // Counted from the ground, which stays the same however wide it gets.
    let block = |column: f32, row: f32, wide: f32, high: f32| {
        let corner = pos2(
            rect.left() + column * size,
            rect.bottom() - (row + high) * size,
        );
        // Without a little more, lines of the sky show between blocks.
        Rect::from_min_size(corner, vec2(wide, high) * size + Vec2::splat(0.4))
    };

    style::fade(&painter, rect, color(place.sky[0]), color(place.sky[1]));
    if place.has_stars {
        for star in 0..columns {
            let at = mix(seed, star + 900);
            let row = 12.0 + (at >> 8) as f32 % 10.0;
            let star = block((at % columns) as f32 + 0.4, row, 0.22, 0.22);
            painter.rect_filled(star, 0.0, Color32::from_white_alpha(110));
        }
    }
    let sun = (columns as f32 * (0.55 + (seed >> 4 & 15) as f32 / 50.0)).floor();
    for (around, light) in [(3.0, 14), (1.5, 26), (0.0, 215)] {
        let wide = 3.0 + around * 2.0;
        let sun = block(sun - around, 14.5 - around, wide, wide);
        painter.rect_filled(sun, 0.0, Color32::from_white_alpha(light));
    }
    for cloud in 0..=columns / 14 {
        let at = mix(seed, cloud + 500);
        let (column, row) = ((at % columns) as f32, 13.0 + (at >> 9 & 7) as f32);
        let wide = 5.0 + (at >> 14 & 5) as f32;
        let white = Color32::from_white_alpha(28);
        painter.rect_filled(block(column, row, wide, 1.0), 0.0, white);
        painter.rect_filled(block(column + 1.0, row + 1.0, wide - 3.0, 1.0), 0.0, white);
    }

    for (nearness, hill) in place.hills.iter().enumerate() {
        let near = nearness as f32;
        let shift = (seed >> (nearness * 6) & 63) as f32;
        let height = |column: u32| {
            let along = column as f32 + shift;
            let wave = (along * (0.17 - near * 0.03)).sin() * (2.4 - near * 0.5)
                + (along * 0.41).sin() * 0.9;
            (11.0 - near * 3.6 + wave).round().max(1.0)
        };
        for column in 0..columns {
            let (left, top) = (column as f32, height(column));
            painter.rect_filled(block(left, 0.0, 1.0, top), 0.0, color(*hill));
            let at = mix(seed, column + 100 * (nearness as u32 + 1));
            if nearness == 0 {
                continue;
            }
            let has_tree = at.is_multiple_of(9) && column % 3 == 0;
            if nearness == 2 {
                painter.rect_filled(block(left, top - 1.0, 1.0, 1.0), 0.0, color(place.grass));
                // Blocks are not all alike.
                if at % 5 < 2 && top > 2.0 {
                    let row = (at >> 6) as f32 % (top - 1.0);
                    let stone = block(left, row.floor(), 1.0, 1.0);
                    painter.rect_filled(stone, 0.0, Color32::from_white_alpha(9));
                }
            }
            if has_tree {
                let leaves = if nearness == 2 {
                    color(place.leaves)
                } else {
                    color(place.leaves).lerp_to_gamma(color(*hill), 0.55)
                };
                let trunk = 1.0 + (at >> 5 & 1) as f32;
                let bark = color(0x4a_3222).lerp_to_gamma(color(*hill), 0.35);
                painter.rect_filled(block(left, top, 1.0, trunk), 0.0, bark);
                let crown = top + trunk;
                painter.rect_filled(block(left - 2.0, crown, 5.0, 2.0), 0.0, leaves);
                painter.rect_filled(block(left - 1.0, crown + 2.0, 3.0, 1.0), 0.0, leaves);
                let light = Color32::from_white_alpha(18);
                painter.rect_filled(block(left - 1.0, crown + 1.0, 2.0, 1.0), 0.0, light);
            }
        }
    }
}

/// Paints the face of an account, eight blocks wide and high.
pub(crate) fn face(painter: &Painter, rect: Rect, name: &str) {
    const SKIN: [u32; 5] = [0xf0_c9a4, 0xd9_a47a, 0xb0_7a50, 0x7d_5236, 0x58_3a28];
    const HAIR: [u32; 7] = [
        0x2b_1d16, 0x5a_3a22, 0x9a_6a34, 0xd9_b25a, 0xa8_4a2a, 0x35_cdbd, 0xe0_702f,
    ];
    const EYES: [u32; 4] = [0x3a_6ea5, 0x3f_7f4a, 0x5a_3a22, 0x6a_4a9a];
    let seed = seed(name);
    let pick = |colors: &[u32], at: u32| color(colors[mix(seed, at) as usize % colors.len()]);
    let (skin, hair, eyes) = (pick(&SKIN, 1), pick(&HAIR, 2), pick(&EYES, 3));
    let shade = |of: Color32| of.lerp_to_gamma(Color32::BLACK, 0.18);
    let size = rect.size() / 8.0;
    let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    let paint = |left: f32, top: f32, wide: f32, high: f32, color: Color32| {
        let corner = rect.min + vec2(left, top) * size;
        let blocks = Rect::from_min_size(corner, vec2(wide, high) * size + Vec2::splat(0.4));
        painter.rect_filled(blocks, 0.0, color);
    };
    paint(0.0, 0.0, 8.0, 8.0, skin);
    paint(0.0, 0.0, 8.0, 2.0, hair);
    paint(0.0, 0.0, 8.0, 1.0, shade(hair));
    match mix(seed, 4) % 4 {
        0 => {
            paint(0.0, 2.0, 1.0, 1.0, hair);
            paint(7.0, 2.0, 1.0, 1.0, hair);
        }
        1 => {
            paint(0.0, 2.0, 1.0, 5.0, hair);
            paint(7.0, 2.0, 1.0, 5.0, hair);
        }
        2 => paint(0.0, 2.0, 4.0, 1.0, hair),
        _ => paint(3.0, 2.0, 5.0, 1.0, hair),
    }
    for (white, iris) in [(1.0, 2.0), (6.0, 5.0)] {
        paint(white, 4.0, 1.0, 1.0, Color32::WHITE);
        paint(iris, 4.0, 1.0, 1.0, eyes);
    }
    paint(3.0, 5.0, 2.0, 1.0, shade(skin));
    if mix(seed, 5).is_multiple_of(3) {
        paint(1.0, 6.0, 6.0, 2.0, hair);
        paint(3.0, 6.0, 2.0, 1.0, shade(skin));
    } else {
        paint(2.0, 6.0, 4.0, 1.0, shade(shade(skin)));
    }
}
