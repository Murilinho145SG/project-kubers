//! How creatures find their way around what stands in it.

use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use crate::bytes::Place;
use crate::chunk::State;
use crate::fluids::LAVA;
use crate::solid::{Size, Solids};

/// How many places are looked at before the nearest one has to do.
const MOST: usize = 300;
/// As deep as a creature goes down without being hurt.
const DROP: i32 = 3;
/// What going one block costs, straight and across.
const STRAIGHT: u32 = 10;
const ACROSS: u32 = 14;
/// What it costs more where it is wet.
const WET: u32 = 60;
/// What hurts whoever is in it or on it.
const HURTS: [&str; 9] = [
    "minecraft:cactus",
    "minecraft:campfire",
    "minecraft:fire",
    "minecraft:magma_block",
    "minecraft:powder_snow",
    "minecraft:soul_campfire",
    "minecraft:soul_fire",
    "minecraft:sweet_berry_bush",
    "minecraft:wither_rose",
];

struct Ground<'a> {
    solids: Solids<'a>,
    /// How many places it takes up around the middle one, and upwards.
    around: i32,
    high: i32,
    /// What each place costs, unless nobody can stand there.
    known: RefCell<HashMap<Place, Option<u32>>>,
}

fn up(place: Place, by: i32) -> Place {
    Place {
        y: place.y + by,
        ..place
    }
}

/// Roughly how far it is.
fn far(from: Place, to: Place) -> u32 {
    let (x, z) = (from.x.abs_diff(to.x), from.z.abs_diff(to.z));
    let across = x.min(z);
    ACROSS * across + STRAIGHT * (x.max(z) - across) + STRAIGHT * from.y.abs_diff(to.y)
}

impl Ground<'_> {
    fn hurts(&self, state: State) -> bool {
        let states = self.solids.states;
        states.liquid(state).is_some_and(|it| it.fluid == LAVA)
            || HURTS.contains(&states.block(state))
    }

    /// Whether there is room at the height of its feet, or above them.
    fn is_free(&self, place: Place, is_at_feet: bool) -> bool {
        let Some(state) = (self.solids.look)(place) else {
            return false;
        };
        let fits = match self.solids.states.shape(state) {
            None => true,
            // It walks over these.
            Some(shape) => is_at_feet && shape.bottom == 0 && shape.top <= 8,
        };
        fits && !self.hurts(state)
    }

    fn stands(&self, place: Place) -> Option<u32> {
        *self
            .known
            .borrow_mut()
            .entry(place)
            .or_insert_with(|| self.look_at(place))
    }

    fn look_at(&self, place: Place) -> Option<u32> {
        let states = self.solids.states;
        let here = (self.solids.look)(place)?;
        let is_wet = states.liquid(here).is_some();
        let below = (self.solids.look)(up(place, -1))?;
        let carries = states.shape(here).is_some()
            || states
                .shape(below)
                .is_some_and(|shape| (14..=16).contains(&shape.top));
        if self.hurts(below) || !carries && !is_wet {
            return None;
        }
        let around = -self.around..=self.around;
        for x in around.clone() {
            for z in around.clone() {
                for y in 0..self.high {
                    let beside = Place {
                        x: place.x + x,
                        y: place.y + y,
                        z: place.z + z,
                    };
                    if !self.is_free(beside, y == 0) {
                        return None;
                    }
                }
            }
        }
        Some(if is_wet { WET } else { 0 })
    }

    /// Where one gets by going to a side, with what it costs.
    fn beside(&self, from: Place, x: i32, z: i32) -> Option<(Place, u32)> {
        let to = Place {
            x: from.x + x,
            z: from.z + z,
            ..from
        };
        if x != 0 && z != 0 {
            // Not around corners.
            let [one, other] = [(x, 0), (0, z)].map(|(x, z)| Place {
                x: from.x + x,
                z: from.z + z,
                ..from
            });
            self.stands(one).and(self.stands(other))?;
            return Some((to, ACROSS + self.stands(to)?));
        }
        if let Some(cost) = self.stands(to) {
            return Some((to, STRAIGHT + cost));
        }
        let above = up(to, 1);
        if self.is_free(up(from, self.high), false)
            && let Some(cost) = self.stands(above)
        {
            return Some((above, 2 * STRAIGHT + cost));
        }
        for down in 1..=DROP {
            if !self.is_free(up(to, self.high - down), false) {
                return None;
            }
            let below = up(to, -down);
            if let Some(cost) = self.stands(below) {
                return Some((below, 2 * STRAIGHT + cost));
            }
        }
        None
    }
}

/// The places to go through, without the first one: all the way to `to`, or as
/// near to it as there is a way. Nothing if there is none at all.
pub(super) fn find(from: Place, to: Place, size: Size, solids: Solids<'_>) -> Option<Vec<Place>> {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the largest creatures are a few hundred blocks high, and get by with less"
    )]
    let whole = |side: f64| side.ceil() as i32;
    let ground = Ground {
        solids,
        around: whole((size.wide - 1.0) / 2.0).clamp(0, 3),
        high: whole(size.high).clamp(1, 6),
        known: RefCell::default(),
    };
    let mut open = BinaryHeap::from([Reverse((far(from, to), 0, from))]);
    // How each was reached best, and for how much.
    let mut reached: HashMap<Place, (Place, u32)> = HashMap::from([(from, (from, 0))]);
    let mut nearest = (far(from, to), from);
    for _ in 0..MOST {
        let Some(Reverse((_, cost, at))) = open.pop() else {
            break;
        };
        if reached.get(&at).is_some_and(|(_, best)| *best < cost) {
            continue;
        }
        nearest = nearest.min((far(at, to), at));
        if at == to {
            break;
        }
        for (x, z) in [-1, 0, 1]
            .into_iter()
            .flat_map(|x| [-1, 0, 1].map(|z| (x, z)))
        {
            if (x, z) == (0, 0) {
                continue;
            }
            let Some((next, more)) = ground.beside(at, x, z) else {
                continue;
            };
            let cost = cost + more;
            if reached.get(&next).is_none_or(|(_, best)| cost < *best) {
                reached.insert(next, (at, cost));
                open.push(Reverse((cost + far(next, to), cost, next)));
            }
        }
    }
    let (_, mut at) = nearest;
    let mut way = Vec::new();
    while at != from {
        way.push(at);
        at = reached.get(&at)?.0;
    }
    way.reverse();
    (!way.is_empty()).then_some(way)
}

#[cfg(test)]
mod tests {
    use super::find;
    use crate::bytes::Place;
    use crate::mobs::step::{Step, Walk};
    use crate::sight::angles;
    use crate::solid::{Size, Solids};
    use crate::states::States;

    const COW: Size = Size {
        wide: 0.9,
        high: 1.4,
    };
    const FROM: Place = Place { x: 0, y: 0, z: 0 };

    fn states() -> States {
        let block = |id: u16, kind: &str| {
            serde_json::json!({
                "definition": {"type": kind},
                "states": [{"id": id, "default": true}],
            })
        };
        let report = serde_json::json!({
            "minecraft:air": block(0, "minecraft:air"),
            "minecraft:stone": block(1, "minecraft:block"),
            "minecraft:magma_block": block(2, "minecraft:magma"),
        });
        States::new(serde_json::from_value(report).unwrap())
    }

    fn way(to: Place, look: &dyn Fn(Place) -> u16) -> Option<Vec<Place>> {
        let states = states();
        let look = |place| Some(look(place));
        let solids = Solids {
            look: &look,
            states: &states,
        };
        find(FROM, to, COW, solids)
    }

    #[test]
    fn it_goes_around_walls_and_what_hurts() {
        let to = Place { x: 6, ..FROM };
        let look = |place: Place| match place {
            Place { y: -1, x: 3, z: 0 } => 2,
            Place { y: ..0, .. } | Place { x: 4, z: -9..3, .. } => 1,
            _ => 0,
        };
        let way = way(to, &look).unwrap();
        assert_eq!(way.last(), Some(&to));
        assert!(way.iter().all(|at| (at.x, at.z) != (3, 0)));
        assert!(way.iter().any(|at| at.z >= 3));
    }

    #[test]
    fn it_does_not_go_where_it_would_fall_deep() {
        let to = Place { x: 6, ..FROM };
        let look = |place: Place| u16::from(place.y < 0 && place.x < 3);
        let way = way(to, &look).unwrap();
        assert_eq!(way.last(), Some(&Place { x: 2, ..FROM }));
        let alone = |place: Place| u16::from(place.y < 0 && place.x == 0 && place.z == 0);
        assert_eq!(self::way(to, &alone), None);
    }

    #[test]
    fn it_jumps_up_what_the_way_leads_to() {
        let states = states();
        let look = |place: Place| Some(u16::from(place.y < 0 || place.y == 0 && place.x >= 2));
        let solids = Solids {
            look: &look,
            states: &states,
        };
        let to = Place { x: 4, y: 1, z: 0 };
        assert_eq!(find(FROM, to, COW, solids).unwrap().last(), Some(&to));
        let mut step = Step {
            at: [0.5, 0.0, 0.5],
            ..Step::default()
        };
        for _ in 0..100 {
            let [yaw, _] = angles([1.0, 0.0, 0.0]);
            let walk = Walk {
                yaw,
                speed: 0.25,
                jumps: step.at[1] < 0.5 && step.at[0] > 1.0,
            };
            step.go((step.at[0] < 4.5).then_some(walk), COW, &solids);
        }
        assert!(
            step.at[0] > 4.4 && (step.at[1] - 1.0).abs() < 1e-6,
            "{step:?}"
        );
    }
}
