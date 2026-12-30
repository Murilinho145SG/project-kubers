//! A made-up mod with machines, whose program does one thing for each command and
//! says what came of it.

use std::fmt::Write;

use kubers_core::{
    KrsBlock, KrsCommand, KrsEnergy, KrsFluid, KrsItem, KrsMod, KrsScreen, KrsSlots, KrsStorage,
    KrsTank, KrsUse,
};

/// Where the mill has to stand for that, and the cell beside it.
pub(crate) const MILL: [i32; 3] = [2, -60, 1];
pub(crate) const CELL: [i32; 3] = [3, -60, 1];

/// What a command has the mod call.
enum Asks {
    /// For a number.
    Number,
    /// For a name and a number.
    Named,
    /// For a number, with the player in front of the rest.
    OfPlayer,
}

/// What is written down for a call.
#[derive(Default)]
struct Request(Vec<u8>);

impl Request {
    fn at(place: [i32; 3]) -> Self {
        place.into_iter().fold(Self::default(), Self::number)
    }

    fn number(mut self, number: i32) -> Self {
        self.0.extend(number.to_le_bytes());
        self
    }

    fn text(self, text: &str) -> Self {
        let mut this = self.number(i32::try_from(text.len()).unwrap());
        this.0.extend(text.as_bytes());
        this
    }
}

/// The commands, each with four letters.
fn commands() -> Vec<(&'static str, &'static str, Asks, Request)> {
    use Asks::{Named, Number, OfPlayer};
    let mill = || Request::at(MILL);
    let cell = || Request::at(CELL);
    let stones = |request: Request, count| request.text("minecraft:stone").number(count);
    let water = |request: Request, count| request.text("minecraft:water").number(count);
    // Behind the side that a pipe comes from.
    let side = || mill().number(0);
    vec![
        ("make", "insert_", Number, stones(mill().text("out"), 3)),
        ("many", "insert_", Number, stones(mill().text("out"), 65)),
        ("used", "extract_", Number, stones(mill().text("in"), 2)),
        ("none", "insert_", Number, stones(mill().text("no"), 1)),
        ("look", "contents_", Named, mill().text("in")),
        ("pipe", "offer_item_", Number, stones(side(), 100)),
        ("suck", "request_item_", Number, stones(side(), 100)),
        ("load", "add_energy_", Number, mill().number(700)),
        ("burn", "use_energy_", Number, mill().number(600)),
        ("wire", "offer_energy_", Number, side().number(500)),
        ("left", "energy_", Number, mill()),
        ("cell", "add_energy_", Number, cell().number(70)),
        ("rest", "energy_", Number, cell()),
        (
            "pour",
            "fill_tank_",
            Number,
            water(mill().text("tank"), 900),
        ),
        (
            "draw",
            "drain_tank_",
            Number,
            water(mill().text("tank"), 900),
        ),
        ("tank", "in_tank_", Named, mill().text("tank")),
        ("hose", "offer_fluid_", Number, water(side(), 9000)),
        (
            "barr",
            "set_bar_",
            Number,
            mill().text("progress").number(500),
        ),
        (
            "text",
            "set_text_",
            Number,
            mill().text("status").text("Busy"),
        ),
        (
            "nope",
            "set_text_",
            Number,
            mill().text("other").text("Busy"),
        ),
        ("open", "open_block_", OfPlayer, mill()),
        (
            "note",
            "open_screen_",
            OfPlayer,
            Request::default()
                .text("note")
                .number(1)
                .text("line")
                .text("Hello"),
        ),
    ]
}

/// A program that says what came of each command, and "changed" and "pressed"
/// when that is what it is told.
fn program() -> Vec<u8> {
    let mut parts = String::new();
    let mut does = String::new();
    let mut calls: Vec<_> = commands().iter().map(|(_, call, ..)| *call).collect();
    calls.sort_unstable();
    calls.dedup();
    let mut imports = String::new();
    for call in calls {
        let types = "(param i32 i32) (result i32)";
        writeln!(
            imports,
            r#"(import "kubers" "{call}" (func ${call} {types}))"#
        )
        .unwrap();
    }
    for (at, (name, call, asks, request)) in commands().iter().enumerate() {
        let at = 8192 + 256 * at;
        let mut bytes = String::new();
        for byte in &request.0 {
            write!(bytes, "\\{byte:02x}").unwrap();
        }
        let (start, length) = if matches!(asks, Asks::OfPlayer) {
            (at - 16, request.0.len() + 16)
        } else {
            (at, request.0.len())
        };
        writeln!(parts, "(data (i32.const {at}) \"{bytes}\")").unwrap();
        let name = u32::from_le_bytes(name.as_bytes().try_into().unwrap());
        let names = i32::from(matches!(asks, Asks::Named));
        writeln!(
            does,
            "(if (i32.eq (local.get $name) (i32.const {name})) (then
               (memory.copy (i32.const {before}) (local.get $who) (i32.const 16))
               (call $say (local.get $name) (i32.const {names})
                 (call ${call} (i32.const {start}) (i32.const {length})))
               (return (i32.const 1))))",
            before = at - 16,
        )
        .unwrap();
    }
    let text = format!(
        r#"(module
          (import "kubers" "announce_" (func $announce (param i32 i32) (result i32)))
          (import "kubers" "reply" (func $reply (param i32)))
          {imports}
          (memory (export "memory") 1)
          (data (i32.const 0) "\0a\00\00\00.... +0000")
          (data (i32.const 32) "\07\00\00\00changed")
          (data (i32.const 64) "\07\00\00\00pressed")
          {parts}
          (func (export "kubers_revision") (result i32) (i32.const 3))
          (func (export "kubers_start"))
          (func (export "kubers_buffer") (param i32) (result i32) (i32.const 4096))
          (func (export "kubers_save") (result i32) (i32.const 0))
          (func (export "kubers_load"))
          (func $say (param $name i32) (param $names i32) (param $number i32)
            (local $at i32)
            (if (local.get $names) (then
              (call $reply (i32.const 2048))
              (drop (call $announce (i32.const 2048)
                (i32.add (i32.const 4) (i32.load (i32.const 2048)))))
              (local.set $number
                (i32.load (i32.add (i32.const 2052) (i32.load (i32.const 2048)))))))
            (i32.store (i32.const 4) (local.get $name))
            (i32.store8 (i32.const 9) (i32.const 43))
            (if (i32.lt_s (local.get $number) (i32.const 0)) (then
              (i32.store8 (i32.const 9) (i32.const 45))
              (local.set $number (i32.sub (i32.const 0) (local.get $number)))))
            (local.set $at (i32.const 13))
            (loop $digits
              (i32.store8 (local.get $at)
                (i32.add (i32.const 48) (i32.rem_u (local.get $number) (i32.const 10))))
              (local.set $number (i32.div_u (local.get $number) (i32.const 10)))
              (local.set $at (i32.sub (local.get $at) (i32.const 1)))
              (br_if $digits (i32.gt_u (local.get $at) (i32.const 9))))
            (drop (call $announce (i32.const 0) (i32.const 14))))
          (func (export "kubers_tell") (param $kind i32) (result i32)
            (local $name i32) (local $who i32)
            (if (i32.eq (local.get $kind) (i32.const 13))
              (then (drop (call $announce (i32.const 64) (i32.const 11)))))
            (if (i32.eq (local.get $kind) (i32.const 14))
              (then (drop (call $announce (i32.const 32) (i32.const 11)))))
            (if (i32.ne (local.get $kind) (i32.const 9)) (then (return (i32.const 0))))
            (local.set $name (i32.load (i32.const 4100)))
            ;; Behind the command and the words that came with it, of which there are none.
            (local.set $who (i32.const 4108))
            {does}
            (i32.const 0)))"#
    );
    wat::parse_str(text).unwrap()
}

fn texts(all: &[&str]) -> Vec<String> {
    all.iter().map(|&text| text.to_owned()).collect()
}

/// A mill with all that there is, and a cell that gives energy.
pub(crate) fn made_up() -> KrsMod {
    let slots = |id: &str, usage, takes: Option<&[&str]>| KrsSlots {
        id: id.to_owned(),
        count: 1,
        usage,
        takes: takes.map(texts),
    };
    let block = |id: &str, storage| KrsBlock {
        id: id.to_owned(),
        has_front: false,
        looks: Vec::new(),
        resistance: 1.5,
        storage: Some(storage),
    };
    let energy = |gives| {
        Some(KrsEnergy {
            holds: 1000,
            takes: 100,
            gives,
        })
    };
    let mill = KrsStorage {
        slots: vec![
            slots("in", KrsUse::Input, Some(&["minecraft:stone"])),
            slots("out", KrsUse::Output, None),
        ],
        tanks: vec![KrsTank {
            id: "tank".to_owned(),
            holds: 2500,
            usage: KrsUse::Storage,
            takes: Some(texts(&["minecraft:water", "works:juice"])),
        }],
        energy: energy(0),
        screen: Some(KrsScreen {
            id: "mill".to_owned(),
            shows_inventory: true,
            bars: texts(&["progress"]),
            buttons: texts(&["go"]),
            texts: texts(&["status"]),
        }),
    };
    let cell = KrsStorage {
        energy: energy(30),
        ..KrsStorage::default()
    };
    let command = |(id, ..): &(&str, _, _, _)| KrsCommand {
        id: (*id).to_owned(),
        is_for_operators: false,
    };
    KrsMod {
        id: "works".to_owned(),
        name: "Works".to_owned(),
        blocks: vec![block("mill", mill), block("cell", cell)],
        screens: vec![KrsScreen {
            id: "note".to_owned(),
            shows_inventory: false,
            bars: Vec::new(),
            buttons: texts(&["ok"]),
            texts: texts(&["line"]),
        }],
        fluids: vec![KrsFluid {
            id: "juice".to_owned(),
            bucket: "juice_bucket".to_owned(),
            is_thick: false,
        }],
        items: vec![KrsItem {
            id: "juice_bucket".to_owned(),
            stack: 1,
            is_usable: false,
            is_food: false,
            blow: None,
        }],
        mobs: Vec::new(),
        loot: [].into(),
        resistances: [].into(),
        commands: commands().iter().map(command).collect(),
        asks: Vec::new(),
        program: program(),
    }
}
