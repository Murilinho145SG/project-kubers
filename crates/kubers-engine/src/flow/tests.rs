use std::cell::RefCell;

use kubers_core::KrsFluid;

use super::*;

/// The numbers of what the made-up game has.
const STONE: State = 1;
const FLOWER: State = 2;
const DRY_FENCE: State = 3;
const WET_FENCE: State = 4;
const WATER_AT: State = 10;
const LAVA_AT: State = 30;
/// Behind all others.
const SYRUP_AT: State = LAVA_AT + 16;

fn states() -> States {
    let level = |first: State| {
        let forms = (0..16).map(|level| {
            let id = first + level;
            format!(
                r#"{{"id": {id}, "default": {}, "properties": {{"level": "{level}"}}}}"#,
                level == 0
            )
        });
        forms.collect::<Vec<_>>().join(",")
    };
    let report = format!(
        r#"{{
          "minecraft:air": {{"definition": {{"type": "minecraft:air"}}, "states": [{{"id": 0, "default": true}}]}},
          "minecraft:stone": {{"definition": {{"type": "minecraft:block"}}, "states": [{{"id": 1, "default": true}}]}},
          "minecraft:poppy": {{"definition": {{"type": "minecraft:flower"}}, "states": [{{"id": 2, "default": true}}]}},
          "minecraft:oak_fence": {{"definition": {{"type": "minecraft:fence"}}, "states": [
            {{"id": 3, "default": true, "properties": {{"waterlogged": "false"}}}},
            {{"id": 4, "properties": {{"waterlogged": "true"}}}}]}},
          "minecraft:cobblestone": {{"definition": {{"type": "minecraft:block"}}, "states": [{{"id": 5, "default": true}}]}},
          "minecraft:obsidian": {{"definition": {{"type": "minecraft:block"}}, "states": [{{"id": 6, "default": true}}]}},
          "minecraft:water": {{"definition": {{"type": "minecraft:liquid"}}, "states": [{}]}},
          "minecraft:lava": {{"definition": {{"type": "minecraft:liquid"}}, "states": [{}]}}
        }}"#,
        level(WATER_AT),
        level(LAVA_AT),
    );
    let mut states = States::new(serde_json::from_str(&report).unwrap());
    let syrup = KrsFluid {
        id: "syrup".to_owned(),
        bucket: "syrup_bucket".to_owned(),
        is_thick: true,
    };
    states.add_fluid("try", &syrup).unwrap();
    states
}

/// A floor of stone at 0, with air above it.
struct Land {
    states: States,
    blocks: RefCell<HashMap<Place, State>>,
}

fn at(x: i32, y: i32, z: i32) -> Place {
    Place { x, y, z }
}

impl Land {
    fn new(blocks: &[(Place, State)]) -> Self {
        Self {
            states: states(),
            blocks: RefCell::new(blocks.iter().copied().collect()),
        }
    }

    fn get(&self, place: Place) -> State {
        let floor = if place.y <= 0 { STONE } else { 0 };
        *self.blocks.borrow().get(&place).unwrap_or(&floor)
    }

    /// What fluid is there, by how much.
    fn amount(&self, x: i32, y: i32, z: i32) -> u8 {
        let there = self.states.liquid(self.get(at(x, y, z)));
        there.map_or(0, |it| it.amount)
    }

    /// Has all flow until nothing moves any more.
    fn settle(&self) {
        for _ in 0..60 {
            let all: Vec<_> = self.blocks.borrow().keys().copied().collect();
            let mut is_still = true;
            for place in all {
                let mut flow = Flow {
                    states: &self.states,
                    look: |place| Some(self.get(place)),
                    known: HashMap::new(),
                    changes: Vec::new(),
                    stone: Some(STONE),
                };
                flow.go(place).unwrap();
                for change in flow.changes {
                    is_still = false;
                    self.blocks.borrow_mut().insert(change.place, change.new);
                }
            }
            if is_still {
                return;
            }
        }
        panic!("it goes on without end");
    }
}

#[test]
fn a_fluid_gets_less_with_each_block() {
    let land = Land::new(&[(at(0, 1, 0), WATER_AT)]);
    land.settle();
    let row = [0, 1, 2, 7, 8].map(|x| land.amount(x, 1, 0));
    assert_eq!(row, [8, 7, 6, 1, 0]);
    assert_eq!(land.amount(3, 1, -4), 1);

    // Syrup is as thick as lava.
    let land = Land::new(&[(at(0, 1, 0), SYRUP_AT)]);
    land.settle();
    assert_eq!([1, 2, 3, 4].map(|x| land.amount(x, 1, 0)), [6, 4, 2, 0]);
    assert_eq!(land.get(at(1, 1, 0)), SYRUP_AT + 2);

    // It dries up without its source.
    land.blocks.borrow_mut().insert(at(0, 1, 0), 0);
    land.settle();
    assert!(land.blocks.borrow().values().all(|state| *state == 0));
}

#[test]
fn a_fluid_goes_where_it_falls() {
    let land = Land::new(&[(at(0, 1, 0), WATER_AT), (at(3, 0, 0), 0)]);
    land.settle();
    let row = [-1, 1, 2, 3, 4].map(|x| land.amount(x, 1, 0));
    assert_eq!(row, [0, 7, 6, 5, 0]);
    // What falls is full again.
    assert_eq!(land.get(at(3, 0, 0)), WATER_AT + 8);

    let land = Land::new(&[(at(0, 4, 0), WATER_AT)]);
    land.settle();
    // In the air its source has room to all sides, and what flows has not.
    assert_eq!([1, 2].map(|x| land.amount(x, 4, 0)), [7, 0]);
    assert_eq!([1, 2, 3].map(|x| land.amount(x, 1, 0)), [8, 7, 6]);
}

#[test]
fn only_water_comes_from_between_two_sources() {
    let both = |fluid| {
        let land = Land::new(&[(at(-1, 1, 0), fluid), (at(1, 1, 0), fluid)]);
        land.settle();
        land.get(at(0, 1, 0))
    };
    assert_eq!(both(WATER_AT), WATER_AT);
    assert_eq!(both(LAVA_AT), LAVA_AT + 2);
    assert_eq!(both(SYRUP_AT), SYRUP_AT + 2);
}

#[test]
fn a_fluid_washes_flowers_away_and_stops_at_fences() {
    let land = Land::new(&[
        (at(0, 1, 0), WATER_AT),
        (at(1, 1, 0), FLOWER),
        (at(-1, 1, 0), DRY_FENCE),
        (at(0, 1, 5), WET_FENCE),
    ]);
    land.settle();
    assert_eq!(land.get(at(1, 1, 0)), WATER_AT + 1);
    assert_eq!(land.get(at(-1, 1, 0)), DRY_FENCE);
    // What is in a block feeds what flows around it, and stays there.
    assert_eq!(land.get(at(0, 1, 5)), WET_FENCE);
    assert_eq!(land.amount(0, 1, 4), 7);
}

#[test]
fn lava_and_water_make_stone() {
    let land = Land::new(&[(at(0, 3, 0), LAVA_AT), (at(0, 1, 0), WATER_AT)]);
    let states = &land.states;
    let hardened = |place, lava| {
        let look = |place| Some(land.get(place));
        hardened(states.liquid(lava)?, place, states, look)
    };
    assert_eq!(hardened(at(1, 1, 0), LAVA_AT), Some(6));
    assert_eq!(hardened(at(0, 1, 1), LAVA_AT + 2), Some(5));
    // Water below does nothing to it, and syrup is no lava.
    assert_eq!(hardened(at(0, 2, 0), LAVA_AT), None);
    assert_eq!(hardened(at(1, 1, 0), SYRUP_AT), None);
    land.settle();
    assert_eq!(land.get(at(0, 1, 0)), STONE);
}

#[test]
fn a_fluid_waits_at_the_end_of_what_is_seen() {
    let states = states();
    let mut flow = Flow {
        states: &states,
        look: |place: Place| {
            (place.x < 2).then_some(if place == at(0, 1, 0) { WATER_AT } else { 0 })
        },
        known: HashMap::new(),
        changes: Vec::new(),
        stone: None,
    };
    // Straight down it can go, but not to the sides.
    assert_eq!(flow.go(at(0, 1, 0)), Ok(()));
    assert_eq!(flow.changes.len(), 1);
    flow.known.insert(at(0, 0, 0), STONE);
    flow.changes.clear();
    assert_eq!(flow.go(at(0, 1, 0)), Err(Unseen));
    assert!(flow.changes.is_empty());
}
