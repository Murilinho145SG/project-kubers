//! What there is to see in the world at one tick, and how games learn of it.
//!
//! Each tick puts together a [`Moment`]: where everyone and everything is, and
//! the packet that says so, made once for all who see it. What of that a player
//! sees is found out in that player's own task, and so on all cores at once.

use std::collections::HashMap;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, OnceLock};

use crate::bytes::Put;
use crate::frame::{Frames, add, packet};
use crate::mobs::Traits;
use crate::numbers::Numbers;
use crate::players::{Now, Player, Spot};
use crate::stack::{Stack, put_stack};
use crate::world::ColumnAt;

/// How many columns wide the squares are that things are looked for in.
const SQUARE: i32 = 8;

/// Gives the numbers that games know players and things by.
#[derive(Debug, Default)]
pub(crate) struct Ids(AtomicI32);

impl Ids {
    /// One that nothing else in the world has.
    pub(crate) fn next(&self) -> i32 {
        // None is there for a player's own game.
        self.0.fetch_add(1, Ordering::Relaxed) + 1
    }
}

/// An angle as one byte.
fn angle(degrees: f32) -> u8 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is less than a whole turn, and so fits"
    )]
    let part = (degrees.rem_euclid(360.0) * 256.0 / 360.0) as u16;
    part.to_le_bytes()[0]
}

fn square(column: ColumnAt) -> (i32, i32) {
    (column.x.div_euclid(SQUARE), column.z.div_euclid(SQUARE))
}

/// All that there is to see at one tick.
#[derive(Debug, Default)]
pub(crate) struct Moment {
    pub(crate) tick: u64,
    seen: HashMap<i32, Arc<Seen>>,
    squares: HashMap<(i32, i32), Vec<i32>>,
}

impl Moment {
    /// What there is right after `last`.
    pub(crate) fn after(
        last: &Self,
        players: Vec<(Arc<Player>, Now)>,
        player_type: i32,
        things: Vec<Arc<Seen>>,
        numbers: &Numbers,
    ) -> Self {
        let players = players.into_iter().map(|(player, now)| {
            let body = Body {
                head: now.spot.yaw,
                id: player.id,
                uuid: player.uuid,
                kind: player_type,
                spot: now.spot,
                motion: [0.0; 3],
                about: About::Player,
            };
            let old = last.seen.get(&player.id);
            let moved = old.and_then(|old| moved(&old.body, &now, numbers));
            Arc::new(Seen::new(body, moved, None))
        });
        let mut moment = Self {
            tick: last.tick + 1,
            ..Self::default()
        };
        for seen in players.chain(things) {
            let square = moment.squares.entry(square(seen.column)).or_default();
            square.push(seen.body.id);
            moment.seen.insert(seen.body.id, seen);
        }
        moment
    }

    /// All whose column is no further away than `distance`.
    pub(crate) fn around(&self, at: ColumnAt, distance: i32) -> impl Iterator<Item = &Seen> {
        let corner = |by: i32| {
            square(ColumnAt {
                x: at.x + by,
                z: at.z + by,
            })
        };
        let (from, to) = (corner(-distance), corner(distance));
        let squares = (from.0..=to.0).flat_map(move |x| (from.1..=to.1).map(move |z| (x, z)));
        squares
            .filter_map(|square| self.squares.get(&square))
            .flatten()
            .filter_map(|id| self.seen.get(id))
            .map(AsRef::as_ref)
            .filter(move |seen| {
                let (x, z) = (seen.column.x - at.x, seen.column.z - at.z);
                x.abs().max(z.abs()) <= distance
            })
    }
}

/// What games have to know of something besides where it is.
#[derive(Debug, Clone)]
pub(crate) enum About {
    Player,
    /// Items that lie around.
    Items(Stack),
    Creature(Traits),
}

/// A player, a creature, or items that lie around.
#[derive(Debug, Clone)]
pub(crate) struct Body {
    pub(crate) id: i32,
    pub(crate) uuid: u128,
    /// Its number among the kinds of creatures and things.
    pub(crate) kind: i32,
    pub(crate) spot: Spot,
    /// Where its head looks, which need not be where it goes.
    pub(crate) head: f32,
    /// How far it goes in a tick. Games work that out themselves for players.
    pub(crate) motion: [f64; 3],
    pub(crate) about: About,
}

/// Someone took up items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Taken {
    pub(crate) by: i32,
    pub(crate) count: i32,
}

/// How others see something at one tick.
#[derive(Debug)]
pub(crate) struct Seen {
    pub(crate) body: Body,
    column: ColumnAt,
    /// What changed since the tick before.
    pub(crate) moved: Option<Frames>,
    pub(crate) taken: Option<Taken>,
    appears: OnceLock<Frames>,
    is_there: OnceLock<Frames>,
}

impl Seen {
    pub(crate) fn new(body: Body, moved: Option<Frames>, taken: Option<Taken>) -> Self {
        Self {
            column: body.spot.column(),
            body,
            moved,
            taken,
            appears: OnceLock::new(),
            is_there: OnceLock::new(),
        }
    }

    /// Makes it appear to someone who did not see it.
    pub(crate) fn appears(&self, numbers: &Numbers) -> &Frames {
        self.appears.get_or_init(|| {
            let Body { spot, .. } = &self.body;
            let mut packet = packet(numbers.play_to.add_entity);
            packet.var(self.body.id);
            packet.raw(&self.body.uuid.to_be_bytes());
            packet.var(self.body.kind);
            for at in [spot.x, spot.y, spot.z] {
                packet.double(at);
            }
            put_motion(&mut packet, self.body.motion);
            packet.byte(angle(spot.pitch));
            packet.byte(angle(spot.yaw));
            packet.byte(angle(self.body.head));
            // Nothing special about it.
            packet.var(0);
            let mut frames = Vec::new();
            add(&mut frames, &packet);
            if let Some(traits) = self.body.traits(numbers) {
                add(&mut frames, &traits);
            }
            frames.into()
        })
    }

    /// Where it is, for those who missed how it got there.
    pub(crate) fn is_there(&self, numbers: &Numbers) -> &Frames {
        self.is_there.get_or_init(|| {
            let mut frames = Vec::new();
            add(&mut frames, &self.body.is_at(numbers));
            if !matches!(self.body.about, About::Items(_)) {
                add(&mut frames, &head(self.body.id, self.body.head, numbers));
            }
            if let Some(traits) = self.body.traits(numbers) {
                add(&mut frames, &traits);
            }
            frames.into()
        })
    }
}

impl Body {
    /// Adds what tells that it went somewhere, or only its head.
    pub(crate) fn goes_to(
        &self,
        spot: &Spot,
        new_head: f32,
        numbers: &Numbers,
        frames: &mut Vec<u8>,
    ) {
        let id = self.id;
        if *spot != self.spot {
            let (old, new) = (self.spot.parts(), spot.parts());
            let step = |axis: usize| i16::try_from(new[axis] - old[axis]);
            if let (Ok(x), Ok(y), Ok(z)) = (step(0), step(1), step(2)) {
                let mut packet = packet(numbers.play_to.move_entity_pos_rot);
                packet.var(id);
                for step in [x, y, z] {
                    packet.short(step);
                }
                packet.byte(angle(spot.yaw));
                packet.byte(angle(spot.pitch));
                packet.flag(spot.is_on_ground);
                add(frames, &packet);
            } else {
                add(frames, &is_at(id, spot, numbers));
            }
        }
        if *spot != self.spot || angle(new_head) != angle(self.head) {
            add(frames, &head(id, new_head, numbers));
        }
    }

    /// The packet that says what else there is to know of it.
    fn traits(&self, numbers: &Numbers) -> Option<Vec<u8>> {
        match &self.about {
            About::Player => None,
            About::Items(stack) => Some(is_of(self.id, stack, numbers)),
            About::Creature(traits) => Some(traits.packet(self.id, numbers)),
        }
    }

    /// The packet that says where it is.
    pub(crate) fn is_at(&self, numbers: &Numbers) -> Vec<u8> {
        is_at(self.id, &self.spot, numbers)
    }

    /// The packet that says where it goes.
    pub(crate) fn goes(&self, numbers: &Numbers) -> Vec<u8> {
        let mut packet = packet(numbers.play_to.set_entity_motion);
        packet.var(self.id);
        put_motion(&mut packet, self.motion);
        packet
    }
}

/// What a player did since the last tick.
fn moved(old: &Body, now: &Now, numbers: &Numbers) -> Option<Frames> {
    let mut frames = Vec::new();
    old.goes_to(&now.spot, now.spot.yaw, numbers, &mut frames);
    if let Some(hand) = now.swung {
        add(&mut frames, &swings(old.id, hand, numbers));
    }
    (!frames.is_empty()).then(|| frames.into())
}

/// The packet that says that someone moved a hand, as games number them.
pub(crate) fn swings(id: i32, hand: u8, numbers: &Numbers) -> Vec<u8> {
    let mut packet = packet(numbers.play_to.animate);
    packet.var(id);
    packet.byte(hand);
    packet
}

fn is_at(id: i32, spot: &Spot, numbers: &Numbers) -> Vec<u8> {
    let mut packet = packet(numbers.play_to.entity_position_sync);
    packet.var(id);
    put_spot(&mut packet, spot);
    packet.flag(spot.is_on_ground);
    packet
}

fn head(id: i32, yaw: f32, numbers: &Numbers) -> Vec<u8> {
    let mut packet = packet(numbers.play_to.rotate_head);
    packet.var(id);
    packet.byte(angle(yaw));
    packet
}

/// The packet that says which items something is.
pub(crate) fn is_of(id: i32, stack: &Stack, numbers: &Numbers) -> Vec<u8> {
    /// Where an item that lies around has that, behind what all things have.
    const ITEM: u8 = 8;
    /// The number of the form that items are told in.
    const FORM: i32 = 7;
    const NO_MORE: u8 = 0xff;
    let mut packet = packet(numbers.play_to.set_entity_data);
    packet.var(id);
    packet.byte(ITEM);
    packet.var(FORM);
    put_stack(&mut packet, Some(stack));
    packet.byte(NO_MORE);
    packet
}

/// A place, no movement, and where someone looks.
pub(crate) fn put_spot(packet: &mut Vec<u8>, spot: &Spot) {
    for at in [spot.x, spot.y, spot.z, 0.0, 0.0, 0.0] {
        packet.double(at);
    }
    packet.float(spot.yaw);
    packet.float(spot.pitch);
}

/// How far something goes in a tick, the way games are told: as parts of the
/// next whole number, all in six bytes.
fn put_motion(packet: &mut Vec<u8>, motion: [f64; 3]) {
    /// Less than that is none.
    const LEAST: f64 = 3.051_944_088_384_301e-5;
    /// More would take more bytes, and nothing here goes as far in a tick.
    const MOST: f64 = 3.0;
    const PARTS: f64 = 32_766.0;
    let motion = motion.map(|part| part.clamp(-MOST, MOST));
    let largest = motion
        .iter()
        .fold(0.0_f64, |most, part| most.max(part.abs()));
    if largest < LEAST {
        packet.byte(0);
        return;
    }
    let scale = largest.ceil();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "all are between none and a few thousand"
    )]
    let whole = |number: f64| number.round() as u64;
    let [x, y, z] = motion.map(|part| whole((part / scale * 0.5 + 0.5) * PARTS));
    let all = (whole(scale) | x << 3 | y << 18 | z << 33).to_le_bytes();
    packet.raw(&[all[0], all[1], all[5], all[4], all[3], all[2]]);
}

#[cfg(test)]
mod tests {
    use super::put_motion;

    #[test]
    fn motion_is_told_as_the_game_reads_it() {
        let told = |motion| {
            let mut packet = Vec::new();
            put_motion(&mut packet, motion);
            packet
        };
        assert_eq!(told([0.0, 0.0, 0.00001]), [0]);
        // The way that the game's own `LpVec3` reads it.
        let bytes = told([0.25, -1.5, 0.0]);
        let low = u64::from(bytes[0]) | u64::from(bytes[1]) << 8;
        let high = u32::from_be_bytes(bytes[2..6].try_into().unwrap());
        let all = low | u64::from(high) << 16;
        let scale = f64::from(u8::try_from(all & 3).unwrap());
        let part = |by: u32| {
            let part = u16::try_from(all >> by & 0x7fff).unwrap();
            (f64::from(part) * 2.0 / 32_766.0 - 1.0) * scale
        };
        for (by, wanted) in [(3, 0.25), (18, -1.5), (33, 0.0)] {
            assert!((part(by) - wanted).abs() < 0.001, "{}", part(by));
        }
    }
}
