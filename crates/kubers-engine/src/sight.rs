//! What a player points at.

use crate::bytes::Place;
use crate::shapes::Shape;

/// The numbers of the sides of a block: of each axis the lower and the upper one.
const SIDES: [[usize; 2]; 3] = [[4, 5], [0, 1], [2, 3]];

/// The direction that somebody looks in, by the angles that games tell.
pub(crate) fn direction(yaw: f32, pitch: f32) -> [f64; 3] {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ]
}

/// The angles, sideways and down, that somebody looks at who looks that way.
pub(crate) fn angles([x, y, z]: [f64; 3]) -> [f32; 2] {
    #[expect(clippy::cast_possible_truncation, reason = "games tell no more of it")]
    [(-x).atan2(z), -y.atan2(x.hypot(z))].map(|angle| angle.to_degrees() as f32)
}

/// The first block on the way from `eyes`, no further than `reach`, and the side
/// of it that is hit. `shape` tells what each one fills of its place.
pub(crate) fn target(
    eyes: [f64; 3],
    direction: [f64; 3],
    reach: f64,
    shape: impl Fn(Place) -> Option<Shape>,
) -> Option<(Place, usize)> {
    let mut at = eyes.map(whole);
    // How far it is until the next block on each axis.
    let next = |axis: usize, at: i32| {
        let edge = f64::from(at) + if direction[axis] > 0.0 { 1.0 } else { 0.0 };
        if direction[axis] == 0.0 {
            f64::INFINITY
        } else {
            (edge - eyes[axis]) / direction[axis]
        }
    };
    loop {
        let [x, y, z] = at;
        let place = Place { x, y, z };
        let hit = shape(place).and_then(|shape| enter(eyes, direction, at, shape));
        if let Some((far, side)) = hit {
            return (far <= reach).then_some((place, side));
        }
        let far = [0, 1, 2].map(|axis| next(axis, at[axis]));
        let axis = (0..3).min_by(|a, b| far[*a].total_cmp(&far[*b]))?;
        if far[axis] > reach {
            return None;
        }
        at[axis] += if direction[axis] > 0.0 { 1 } else { -1 };
    }
}

/// How far it is to what a block fills of its place, and through which side.
fn enter(eyes: [f64; 3], direction: [f64; 3], at: [i32; 3], shape: Shape) -> Option<(f64, usize)> {
    let [x, y, z] = at.map(f64::from);
    let part = |sixteenths: u8| f64::from(sixteenths.min(16)) / 16.0;
    let low = [x, y + part(shape.bottom), z];
    let high = [x + 1.0, y + part(shape.top), z + 1.0];
    let (mut from, mut to, mut side) = (0.0, f64::INFINITY, None);
    for axis in 0..3 {
        if direction[axis] == 0.0 {
            if !(low[axis]..=high[axis]).contains(&eyes[axis]) {
                return None;
            }
            continue;
        }
        let is_down = direction[axis] < 0.0;
        let [near, far] = if is_down {
            [high[axis], low[axis]]
        } else {
            [low[axis], high[axis]]
        };
        let near = (near - eyes[axis]) / direction[axis];
        if near >= from {
            (from, side) = (near, Some(SIDES[axis][usize::from(is_down)]));
        }
        to = f64::min(to, (far - eyes[axis]) / direction[axis]);
    }
    // Whose eyes are in it looks at nothing of it.
    side.filter(|_| from <= to).map(|side| (from, side))
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "no player gets further than the edge of the world"
)]
fn whole(at: f64) -> i32 {
    at.floor() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    const EYES: [f64; 3] = [0.5, 2.62, 0.5];

    #[test]
    fn a_direction_and_its_angles_are_the_same() {
        for (yaw, pitch) in [(0.0, 0.0), (90.0, 30.0), (-135.0, -60.0)] {
            let [a_yaw, a_pitch] = angles(direction(yaw, pitch));
            assert!((a_yaw - yaw).abs() < 0.01 && (a_pitch - pitch).abs() < 0.01);
        }
    }

    fn look(yaw: f32, pitch: f32, filled: &[([i32; 3], Shape)]) -> Option<([i32; 3], usize)> {
        let shape = |Place { x, y, z }| {
            let mut all = filled.iter();
            all.find(|(at, _)| *at == [x, y, z])
                .map(|(_, shape)| *shape)
        };
        let hit = target(EYES, direction(yaw, pitch), 5.0, shape);
        hit.map(|(Place { x, y, z }, side)| ([x, y, z], side))
    }

    #[test]
    fn a_player_points_at_the_first_block_on_the_way() {
        let whole = |at| (at, Shape::WHOLE);
        let wall = [whole([0, 2, 3]), whole([0, 2, 4])];
        // South is where the angles begin, and west comes next.
        assert_eq!(look(0.0, 0.0, &wall), Some(([0, 2, 3], 2)));
        assert_eq!(look(180.0, 0.0, &wall), None);
        assert_eq!(look(90.0, 0.0, &[whole([-3, 2, 0])]), Some(([-3, 2, 0], 5)));
        assert_eq!(look(0.0, 90.0, &[whole([0, 0, 0])]), Some(([0, 0, 0], 1)));
        assert_eq!(look(0.0, -90.0, &[whole([0, 5, 0])]), Some(([0, 5, 0], 0)));
        assert_eq!(look(0.0, 0.0, &[whole([0, 2, 6])]), None);
        // Over half a block, and onto what is behind it.
        let half = [([0, 2, 2], Shape::up_to(8)), whole([0, 2, 3])];
        assert_eq!(look(0.0, 0.0, &half), Some(([0, 2, 3], 2)));
        assert_eq!(look(0.0, 10.0, &half), Some(([0, 2, 2], 2)));
    }

    #[test]
    fn a_player_does_not_point_at_what_their_eyes_are_in() {
        let within = [([0, 2, 0], Shape::WHOLE), ([0, 2, 1], Shape::WHOLE)];
        assert_eq!(look(0.0, 0.0, &within), Some(([0, 2, 1], 2)));
    }
}
