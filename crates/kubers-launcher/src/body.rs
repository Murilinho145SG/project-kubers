//! Paints a player as the game does: boxes with a skin around them, seen from
//! where one likes. Nothing is behind anything else for long, so it does
//! without a third dimension of its own.

use eframe::egui::epaint::Vertex;
use eframe::egui::{
    Color32, ColorImage, Context, Mesh, Painter, Pos2, Rect, Shape, TextureHandle, TextureOptions,
    Vec2, pos2, vec2,
};

use crate::Skin;

/// How wide and high a skin is, in pixels.
const SKIN: f32 = 64.0;
/// How high a player is, in the pixels of the skin.
const HEIGHT: f32 = 32.0;
/// How much more room it takes, for arms and legs that swing.
const ROOM: Vec2 = vec2(24.0, 37.0);

/// A side that covers less than this, in square points, is seen from its edge.
const EDGE_ON: f32 = 0.01;

/// How a player stands.
#[derive(Clone, Copy, Default)]
pub(crate) struct Pose {
    /// How far they are turned, with none facing us, in radians.
    pub(crate) turn: f32,
    /// How far down we look on them, in radians.
    pub(crate) down: f32,
    /// How far arms and legs are swung, in radians.
    pub(crate) swing: f32,
}

/// Gives a skin to the graphics card, pixel for pixel.
pub(crate) fn texture(ctx: &Context, skin: &Skin) -> TextureHandle {
    let image = ColorImage::from_rgba_unmultiplied([64, 64], &skin.pixels);
    ctx.load_texture("skin", image, TextureOptions::NEAREST)
}

/// The body of someone whose skin is not known.
pub(crate) fn shadow(ctx: &Context) -> TextureHandle {
    let pixels = (0..64 * 64).flat_map(|at| {
        let (x, y) = (at % 64, at / 64);
        let is_body = y < 16 && x < 32 || (16..32).contains(&y) || y >= 48 && (16..48).contains(&x);
        if is_body {
            [0x3a, 0x48, 0x57, 0xff]
        } else {
            [0; 4]
        }
    });
    let image = ColorImage::from_rgba_unmultiplied([64, 64], &pixels.collect::<Vec<u8>>());
    ctx.load_texture("no skin", image, TextureOptions::NEAREST)
}

/// Paints the front of the head, with what is worn over it.
pub(crate) fn face(painter: &Painter, rect: Rect, skin: &TextureHandle) {
    for left in [8.0, 40.0] {
        let part = Rect::from_min_size(pos2(left, 8.0), vec2(8.0, 8.0));
        painter.image(skin.id(), rect, part / SKIN, Color32::WHITE);
    }
}

/// Paints a whole player, as large as there is room for.
pub(crate) fn paint(
    painter: &Painter,
    rect: Rect,
    skin: &TextureHandle,
    is_slim: bool,
    pose: Pose,
) {
    let scale = (rect.width() / ROOM.x).min(rect.height() / ROOM.y);
    let feet = pos2(rect.center().x, rect.center().y + HEIGHT * scale / 2.0);
    ground(painter, feet, scale);

    let mut boxes = boxes(is_slim, pose.swing);
    let depth = |each: &Part| pose.seen(each.place(each.middle())).z;
    boxes.sort_by(|one, other| depth(one).total_cmp(&depth(other)));
    let mut mesh = Mesh::with_texture(skin.id());
    for each in &boxes {
        // What is worn lies around the body, so it always comes after.
        for (skin_at, grown) in [(each.skin, 0.0), (each.worn, each.grows)] {
            for face in each.faces(skin_at, grown) {
                face.add_to(&mut mesh, feet, scale, pose);
            }
        }
    }
    painter.add(Shape::mesh(mesh));
}

fn ground(painter: &Painter, feet: Pos2, scale: f32) {
    for (size, light) in [(1.0, 40), (0.8, 40), (0.6, 40)] {
        let size = vec2(9.0, 2.4) * scale * size;
        let shade = Color32::from_black_alpha(light);
        painter.add(Shape::ellipse_filled(feet, size, shade));
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    x: f32,
    y: f32,
    z: f32,
}

const fn point(x: f32, y: f32, z: f32) -> Point {
    Point { x, y, z }
}

impl Pose {
    /// Where a point is as we see it, with `z` towards us.
    fn seen(self, at: Point) -> Point {
        let (sin, cos) = self.turn.sin_cos();
        let (x, z) = (at.x * cos + at.z * sin, at.z * cos - at.x * sin);
        let (sin, cos) = self.down.sin_cos();
        // Around the middle of the body, which stays where it is.
        let y = at.y - HEIGHT / 2.0;
        point(x, y * cos - z * sin + HEIGHT / 2.0, y * sin + z * cos)
    }
}

/// One box of the body. Up is `y`, from the feet, and `z` is to the front.
struct Part {
    least: Point,
    most: Point,
    /// Where its faces begin in the skin, and those of what is worn over it.
    skin: (f32, f32),
    worn: (f32, f32),
    grows: f32,
    /// How far it is swung, around the middle of its upper end.
    swing: f32,
}

fn boxes(is_slim: bool, swing: f32) -> [Part; 6] {
    let arm = if is_slim { 3.0 } else { 4.0 };
    let part = |x: f32, wide: f32, y: f32, high: f32, deep: f32, skin, worn, swing| Part {
        least: point(x, y, -deep / 2.0),
        most: point(x + wide, y + high, deep / 2.0),
        skin,
        worn,
        grows: if high < 12.0 { 0.5 } else { 0.25 },
        swing,
    };
    [
        part(-4.0, 8.0, 24.0, 8.0, 8.0, (0.0, 0.0), (32.0, 0.0), 0.0),
        part(-4.0, 8.0, 12.0, 12.0, 4.0, (16.0, 16.0), (16.0, 32.0), 0.0),
        part(
            -4.0 - arm,
            arm,
            12.0,
            12.0,
            4.0,
            (40.0, 16.0),
            (40.0, 32.0),
            swing,
        ),
        part(
            4.0,
            arm,
            12.0,
            12.0,
            4.0,
            (32.0, 48.0),
            (48.0, 48.0),
            -swing,
        ),
        part(-4.0, 4.0, 0.0, 12.0, 4.0, (0.0, 16.0), (0.0, 32.0), -swing),
        part(0.0, 4.0, 0.0, 12.0, 4.0, (16.0, 48.0), (0.0, 48.0), swing),
    ]
}

/// One side of a box, with its corners in the order of the skin's.
struct Face {
    corners: [Point; 4],
    skin: Rect,
    light: f32,
}

impl Part {
    fn middle(&self) -> Point {
        let (least, most) = (self.least, self.most);
        point(
            f32::midpoint(least.x, most.x),
            f32::midpoint(least.y, most.y),
            f32::midpoint(least.z, most.z),
        )
    }

    /// Where a point of it is once it is swung.
    fn place(&self, at: Point) -> Point {
        let (sin, cos) = self.swing.sin_cos();
        let y = at.y - self.most.y;
        point(
            at.x,
            y * cos - at.z * sin + self.most.y,
            y * sin + at.z * cos,
        )
    }

    fn faces(&self, skin: (f32, f32), grown: f32) -> [Face; 6] {
        let (least, most) = (self.least, self.most);
        let (wide, high, deep) = (most.x - least.x, most.y - least.y, most.z - least.z);
        let (left, right) = (least.x - grown, most.x + grown);
        let (low, top) = (least.y - grown, most.y + grown);
        let (back, front) = (least.z - grown, most.z + grown);
        let face = |x: f32, y: f32, size: Vec2, light: f32, corners: [(f32, f32, f32); 4]| Face {
            corners: corners.map(|(x, y, z)| self.place(point(x, y, z))),
            skin: Rect::from_min_size(pos2(skin.0 + x, skin.1 + y), size),
            light,
        };
        let (side, flat) = (vec2(deep, high), vec2(wide, high));
        // From the top left of each in the skin, then clockwise.
        [
            face(
                deep,
                0.0,
                vec2(wide, deep),
                1.0,
                [
                    (left, top, back),
                    (right, top, back),
                    (right, top, front),
                    (left, top, front),
                ],
            ),
            face(
                deep + wide,
                0.0,
                vec2(wide, deep),
                0.5,
                [
                    (left, low, front),
                    (right, low, front),
                    (right, low, back),
                    (left, low, back),
                ],
            ),
            face(
                0.0,
                deep,
                side,
                0.72,
                [
                    (left, top, back),
                    (left, top, front),
                    (left, low, front),
                    (left, low, back),
                ],
            ),
            face(
                deep,
                deep,
                flat,
                0.94,
                [
                    (left, top, front),
                    (right, top, front),
                    (right, low, front),
                    (left, low, front),
                ],
            ),
            face(
                deep + wide,
                deep,
                side,
                0.8,
                [
                    (right, top, front),
                    (right, top, back),
                    (right, low, back),
                    (right, low, front),
                ],
            ),
            face(
                deep * 2.0 + wide,
                deep,
                flat,
                0.86,
                [
                    (right, top, back),
                    (left, top, back),
                    (left, low, back),
                    (right, low, back),
                ],
            ),
        ]
    }
}

impl Face {
    /// Adds it, unless it looks away from us.
    fn add_to(&self, mesh: &mut Mesh, feet: Pos2, scale: f32, pose: Pose) {
        let seen = self.corners.map(|corner| {
            let at = pose.seen(corner);
            pos2(feet.x + at.x * scale, feet.y - at.y * scale)
        });
        let (across, down) = (seen[1] - seen[0], seen[3] - seen[0]);
        if across.x * down.y - across.y * down.x < EDGE_ON {
            return;
        }
        // Right at its edge the graphics card may take a pixel of the next.
        let skin = self.skin.shrink(0.02) / SKIN;
        let corners = [
            skin.left_top(),
            skin.right_top(),
            skin.right_bottom(),
            skin.left_bottom(),
        ];
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "light is a part of one"
        )]
        let color = Color32::from_gray((self.light * 255.0) as u8);
        #[expect(clippy::cast_possible_truncation, reason = "a body has 72 faces")]
        let first = mesh.vertices.len() as u32;
        let vertices = seen.into_iter().zip(corners);
        mesh.vertices
            .extend(vertices.map(|(pos, uv)| Vertex { pos, uv, color }));
        mesh.add_triangle(first, first + 1, first + 2);
        mesh.add_triangle(first, first + 2, first + 3);
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use super::*;

    /// The parts of the skin that are seen of the head.
    fn seen_of_head(turn: f32) -> Vec<Pos2> {
        let pose = Pose {
            turn,
            ..Pose::default()
        };
        let head = &boxes(false, 0.0)[0];
        let mut seen = Vec::new();
        for face in head.faces(head.skin, 0.0) {
            let mut mesh = Mesh::default();
            face.add_to(&mut mesh, Pos2::ZERO, 1.0, pose);
            if !mesh.is_empty() {
                seen.push(face.skin.min);
            }
        }
        seen
    }

    #[test]
    fn the_side_that_is_turned_to_us_is_seen() {
        assert_eq!(seen_of_head(0.0), [pos2(8.0, 8.0)]);
        assert_eq!(seen_of_head(PI), [pos2(24.0, 8.0)]);
        // A little to our right, their own right cheek comes into sight.
        let turned = seen_of_head(0.5);
        assert!(turned.contains(&pos2(8.0, 8.0)) && turned.contains(&pos2(0.0, 8.0)));
    }

    #[test]
    fn slim_arms_are_narrower_and_still_at_the_shoulder() {
        for (is_slim, wide) in [(false, 4.0), (true, 3.0)] {
            let [_, body, right, left, ..] = boxes(is_slim, 0.0);
            assert_eq!(right.most.x, body.least.x);
            assert_eq!(left.least.x, body.most.x);
            assert_eq!(left.most.x - left.least.x, wide);
        }
    }
}
