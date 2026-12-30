//! Packets that show a player something, or play it.

use crate::bytes::{Place, Put};
use crate::catalog::Catalog;
use crate::chunk::State;
use crate::clock::Clock;
use crate::frame::{Frames, add, frame, packet};
use crate::items::{Items, SLOTS};
use crate::moment::put_spot;
use crate::nbt::Tag;
use crate::numbers::Numbers;
use crate::phrase::Phrase;
use crate::players::{Spot, whole};
use crate::stack::{Stack, put_stack};

/// What a sound is of, by which players set how loud it is.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Of {
    Blocks = 4,
    Monsters = 5,
    Animals = 6,
}

/// How far a sound is heard, and the pieces of a broken block are seen.
pub(crate) const HEARD: f64 = 16.0;
pub(crate) const SEEN: f64 = 64.0;

/// What a game calls its own player.
pub(crate) const OWN_ID: i32 = 0;

/// Puts the player somewhere. The game says `number` once it is there.
pub(crate) fn arrive(spot: &Spot, number: i32, numbers: &Numbers) -> Frames {
    let mut packet = packet(numbers.play_to.player_position);
    packet.var(number);
    put_spot(&mut packet, spot);
    // All of it as it is, and none added to where they were.
    packet.int(0);
    frame(&packet)
}

/// Words right above the hand.
pub(crate) fn above_hand(text: &str, numbers: &Numbers) -> Frames {
    let mut packet = packet(numbers.play_to.system_chat);
    packet.words(text);
    packet.flag(true);
    frame(&packet)
}

/// How words look.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Style {
    pub(crate) color: &'static str,
    pub(crate) is_italic: bool,
}

pub(crate) const WRONG: Style = Style {
    color: "red",
    is_italic: false,
};
/// For what is only said by the way.
pub(crate) const ASIDE: Style = Style {
    color: "gray",
    is_italic: true,
};

/// Words in the chat that each game has in its own language.
pub(crate) fn phrase(phrase: &Phrase, style: Option<Style>, numbers: &Numbers) -> Frames {
    let mut packet = packet(numbers.play_to.system_chat);
    packet.phrase(phrase, style);
    packet.flag(false);
    frame(&packet)
}

/// Something large, and something smaller below.
pub(crate) fn title(text: &str, below: &str, numbers: &Numbers) -> Frames {
    // Both are shown when the larger one comes.
    [small(below, numbers), large(text, numbers)]
        .concat()
        .into()
}

pub(crate) fn large(text: &str, numbers: &Numbers) -> Frames {
    let mut packet = packet(numbers.play_to.set_title_text);
    packet.words(text);
    frame(&packet)
}

pub(crate) fn small(text: &str, numbers: &Numbers) -> Frames {
    let mut packet = packet(numbers.play_to.set_subtitle_text);
    packet.words(text);
    frame(&packet)
}

/// How long titles take to come, stay and take to go, in ticks.
pub(crate) fn title_times(times: [i32; 3], numbers: &Numbers) -> Frames {
    let mut packet = packet(numbers.play_to.set_titles_animation);
    for ticks in times {
        packet.int(ticks);
    }
    frame(&packet)
}

/// Takes the title away, and forgets the times too if they are to be as usual.
pub(crate) fn no_title(is_as_usual: bool, numbers: &Numbers) -> Frames {
    let mut packet = packet(numbers.play_to.clear_titles);
    packet.flag(is_as_usual);
    frame(&packet)
}

/// The time, by the clock of that number.
pub(crate) fn time(clock: &Clock, number: i32, numbers: &Numbers) -> Frames {
    let mut packet = packet(numbers.play_to.set_time);
    packet.long(clock.now().cast_signed());
    packet.count(1);
    packet.var(number);
    // From there on it goes by itself.
    packet.var(clock.time_of_day());
    packet.float(0.0);
    packet.float(1.0);
    frame(&packet)
}

/// How and where a sound is heard.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Heard {
    pub(crate) at: [f64; 3],
    /// What it is of, as the game numbers that.
    pub(crate) of: i32,
    pub(crate) volume: f32,
    pub(crate) pitch: f32,
}

/// A sound by its name, which may be one that only the game has or its packs.
pub(crate) fn named_sound(name: &str, heard: Heard, numbers: &Numbers) -> Frames {
    let mut packet = packet(numbers.play_to.sound);
    packet.var(0);
    packet.string(name);
    // As far as others are heard.
    packet.flag(false);
    put_heard(&mut packet, heard);
    frame(&packet)
}

fn put_heard(packet: &mut Vec<u8>, heard: Heard) {
    packet.var(heard.of);
    for at in heard.at {
        // In eighths of a block.
        packet.int(whole(at * 8.0));
    }
    packet.float(heard.volume);
    packet.float(heard.pitch);
    packet.long(0);
}

pub(crate) fn sound(place: Place, sound: i32, of: Of, numbers: &Numbers) -> Frames {
    let mut packet = packet(numbers.play_to.sound);
    // Zero stands for one that has no number.
    packet.var(sound + 1);
    let heard = Heard {
        at: [place.x, place.y, place.z].map(|at| f64::from(at) + 0.5),
        of: of as i32,
        volume: 1.0,
        pitch: 1.0,
    };
    put_heard(&mut packet, heard);
    frame(&packet)
}

/// Particles, and where they are.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Cloud {
    pub(crate) at: [f64; 3],
    pub(crate) around: [f32; 3],
    pub(crate) speed: f32,
    pub(crate) count: i32,
    pub(crate) kind: i32,
    /// Whether they are seen from afar and by those who want fewer.
    pub(crate) is_forced: bool,
}

pub(crate) fn cloud(cloud: &Cloud, numbers: &Numbers) -> Frames {
    let mut packet = packet(numbers.play_to.level_particles);
    packet.flag(cloud.is_forced);
    packet.flag(false);
    for at in cloud.at {
        packet.double(at);
    }
    for part in cloud.around {
        packet.float(part);
    }
    packet.float(cloud.speed);
    packet.int(cloud.count);
    packet.var(cloud.kind);
    frame(&packet)
}

/// The pieces and the sound of a block that breaks.
pub(crate) fn broken(place: Place, block: State, numbers: &Numbers) -> Frames {
    const BLOCK_BREAKS: i32 = 2001;
    level_event(BLOCK_BREAKS, place, block.into(), numbers)
}

/// The smoke and the sound of lava that goes out.
pub(crate) fn fizz(place: Place, numbers: &Numbers) -> Frames {
    const LAVA_GOES_OUT: i32 = 1501;
    level_event(LAVA_GOES_OUT, place, 0, numbers)
}

fn level_event(event: i32, place: Place, about: i32, numbers: &Numbers) -> Frames {
    let mut packet = packet(numbers.play_to.level_event);
    packet.int(event);
    packet.place(place);
    packet.int(about);
    // Not everywhere at once.
    packet.flag(false);
    frame(&packet)
}

pub(crate) fn effect(effect: i32, level: i32, ticks: i32, numbers: &Numbers) -> Frames {
    /// With particles and a picture.
    const SHOWN: u8 = 2 | 4;
    let mut packet = packet(numbers.play_to.update_mob_effect);
    packet.var(OWN_ID);
    packet.var(effect);
    packet.var(level);
    packet.var(ticks);
    packet.byte(SHOWN);
    frame(&packet)
}

/// These effects are no longer there, if they were.
pub(crate) fn effects_over(effects: &[i32], numbers: &Numbers) -> Frames {
    let mut frames = Vec::new();
    for effect in effects {
        let mut packet = packet(numbers.play_to.remove_mob_effect);
        packet.var(OWN_ID);
        packet.var(*effect);
        add(&mut frames, &packet);
    }
    frames.into()
}

/// Has the game be done with what its player was eating.
pub(crate) fn eaten(numbers: &Numbers) -> Frames {
    const DONE: u8 = 9;
    let mut packet = packet(numbers.play_to.entity_event);
    packet.int(OWN_ID);
    packet.byte(DONE);
    frame(&packet)
}

/// What is in a slot of a screen. The player's own is the first one.
pub(crate) fn slot(
    [window, state]: [i32; 2],
    slot: i16,
    stack: Option<&Stack>,
    numbers: &Numbers,
) -> Frames {
    let mut packet = packet(numbers.play_to.container_set_slot);
    packet.var(window);
    packet.var(state);
    packet.short(slot);
    put_stack(&mut packet, stack);
    frame(&packet)
}

/// Opens a screen of one of the game's kinds. Its title is what somebody called
/// it, or what the game does.
pub(crate) fn screen(
    window: i32,
    kind: i32,
    title: &str,
    own_title: Option<&Tag>,
    numbers: &Numbers,
) -> Frames {
    let mut packet = packet(numbers.play_to.open_screen);
    packet.var(window);
    packet.var(kind);
    match own_title {
        Some(title) => title.put(&mut packet),
        None => packet.phrase(&Phrase::own(title, []), None),
    }
    frame(&packet)
}

/// Something that only games with `NeoForge` know, by its name.
pub(crate) fn payload(name: &str, about: &[u8], numbers: &Numbers) -> Frames {
    let mut packet = packet(numbers.play_to.custom_payload);
    packet.string(name);
    packet.raw(about);
    frame(&packet)
}

/// Opens a screen of a mod. `opening` is what its own part in the game wants to
/// know first.
pub(crate) fn screen_of_mod(
    [window, kind]: [i32; 2],
    title: &str,
    opening: &[u8],
    numbers: &Numbers,
) -> Frames {
    let mut about = Vec::new();
    about.var(window);
    about.var(kind);
    about.phrase(&Phrase::own(title, []), None);
    about.count(opening.len());
    about.raw(opening);
    payload("neoforge:advanced_open_screen", &about, numbers)
}

/// One of the numbers that a screen shows, which has 16 bits.
pub(crate) fn number([window, index, number]: [i32; 3], numbers: &Numbers) -> Frames {
    let mut packet = packet(numbers.play_to.container_set_data);
    packet.var(window);
    for part in [index, number] {
        let [.., high, low] = part.to_be_bytes();
        packet.raw(&[high, low]);
    }
    frame(&packet)
}

/// All that is in a screen, and what hangs on the mouse.
pub(crate) fn content(
    [window, state]: [i32; 2],
    slots: &[Option<Stack>],
    carried: Option<&Stack>,
    numbers: &Numbers,
) -> Frames {
    let mut packet = packet(numbers.play_to.container_set_content);
    packet.var(window);
    packet.var(state);
    packet.count(slots.len());
    for stack in slots {
        put_stack(&mut packet, stack.as_ref());
    }
    put_stack(&mut packet, carried);
    frame(&packet)
}

pub(crate) fn on_mouse(stack: Option<&Stack>, numbers: &Numbers) -> Frames {
    let mut packet = packet(numbers.play_to.set_cursor_item);
    put_stack(&mut packet, stack);
    frame(&packet)
}

pub(crate) fn close_screen(window: i32, numbers: &Numbers) -> Frames {
    let mut packet = packet(numbers.play_to.container_close);
    packet.var(window);
    frame(&packet)
}

/// Moves the lid of a chest, by how many look into it.
pub(crate) fn lid(place: Place, viewers: u8, block: i32, numbers: &Numbers) -> Frames {
    const LID: u8 = 1;
    let mut packet = packet(numbers.play_to.block_event);
    packet.place(place);
    packet.byte(LID);
    packet.byte(viewers);
    packet.var(block);
    frame(&packet)
}

/// All that a player carries, and which of it is in the hand.
pub(crate) fn items(items: &Items, numbers: &Numbers) -> Frames {
    let mut frames = Vec::new();
    let mut content = packet(numbers.play_to.container_set_content);
    content.var(0);
    content.var(0);
    content.count(SLOTS);
    for slot in 0..SLOTS {
        put_stack(&mut content, items.get(slot));
    }
    // Nothing is between two slots.
    put_stack(&mut content, None);
    add(&mut frames, &content);
    let mut held = packet(numbers.play_to.set_held_slot);
    held.count(items.holds());
    add(&mut frames, &held);
    frames.into()
}

/// What a game is told that its player may do, from 0 to 4.
pub(crate) fn level(level: u8, numbers: &Numbers) -> Frames {
    /// The event of level 0, behind which the others are.
    const NONE: u8 = 24;
    let mut packet = packet(numbers.play_to.entity_event);
    packet.int(OWN_ID);
    packet.byte(NONE + level);
    frame(&packet)
}

/// The number of particles that need nothing but a place.
pub(crate) fn plain_particle(name: &str, catalog: &Catalog) -> Option<i32> {
    /// These need to be told more, such as a color.
    const OTHERS: [&str; 18] = [
        "block",
        "block_crumble",
        "block_marker",
        "dragon_breath",
        "dust",
        "dust_color_transition",
        "dust_pillar",
        "effect",
        "entity_effect",
        "falling_dust",
        "flash",
        "instant_effect",
        "item",
        "sculk_charge",
        "shriek",
        "tinted_leaves",
        "trail",
        "vibration",
    ];
    let plain = name.strip_prefix("minecraft:").unwrap_or(name);
    let kind = catalog.known("particle_type", name);
    kind.filter(|_| !OTHERS.contains(&plain))
}
