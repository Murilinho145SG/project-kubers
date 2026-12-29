//! Who is in the world, and how players learn of each other.
//!
//! Each tick puts together a [`Moment`]: where everyone is, and the packet that
//! says so, made once for all who see it. What of that a player sees is found
//! out in that player's own task, and so on all cores at once.

use std::collections::HashMap;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use crate::bytes::{Place, Put};
use crate::frame::{Frames, add, frame, packet};
use crate::items::Items;
use crate::numbers::Numbers;
use crate::outbox::Outbox;
use crate::show;
use crate::world::ColumnAt;

/// How many columns wide the squares are that players are looked for in.
const SQUARE: i32 = 8;
/// Steps are told in parts of a block this small.
const PARTS: f64 = 4096.0;

/// Where a player is and looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Spot {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) z: f64,
    pub(crate) yaw: f32,
    pub(crate) pitch: f32,
    pub(crate) is_on_ground: bool,
}

impl Spot {
    /// The block that the feet are in.
    pub(crate) fn place(&self) -> Place {
        let [x, y, z] = [self.x, self.y, self.z].map(whole);
        Place { x, y, z }
    }

    pub(crate) fn column(&self) -> ColumnAt {
        ColumnAt::of(self.place())
    }

    /// How far the middle of a block is.
    pub(crate) fn distance(&self, to: Place) -> f64 {
        let far = |from: f64, to: i32| from - (f64::from(to) + 0.5);
        let (x, y, z) = (far(self.x, to.x), far(self.y, to.y), far(self.z, to.z));
        (x * x + y * y + z * z).sqrt()
    }

    /// The place in the parts that steps are told in.
    fn parts(&self) -> [i64; 3] {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "no player gets further than the edge of the world"
        )]
        [self.x, self.y, self.z].map(|at| (at * PARTS).round() as i64)
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "no player gets further than the edge of the world"
)]
fn whole(at: f64) -> i32 {
    at.floor() as i32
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

/// Someone who plays.
#[derive(Debug)]
pub(crate) struct Player {
    pub(crate) id: i32,
    pub(crate) uuid: u128,
    pub(crate) name: String,
    pub(crate) outbox: Outbox,
    now: Mutex<Now>,
    items: Mutex<Items>,
    /// Whether the world is to remember them, which it is not when what it has of
    /// them cannot be read.
    pub(crate) is_kept: bool,
}

/// Someone who comes in.
#[derive(Debug)]
pub(crate) struct Newcomer {
    pub(crate) name: String,
    pub(crate) uuid: u128,
    pub(crate) spot: Spot,
    pub(crate) items: Items,
    pub(crate) is_kept: bool,
}

#[derive(Debug, Clone, Copy)]
struct Now {
    spot: Spot,
    /// What the game says once it has put its player where the server wants, until
    /// it does. What it says before of where that is counts for nothing.
    awaited: Option<i32>,
    /// How often it was asked to.
    puts: i32,
    is_sneaking: bool,
    /// The hand that moved since the last tick, as the game numbers it.
    swung: Option<u8>,
}

/// A panic in one player's task must not end the game of the others.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Player {
    pub(crate) fn spot(&self) -> Spot {
        lock(&self.now).spot
    }

    /// Follows what the game says, and gives whether that counts.
    pub(crate) fn go(&self, spot: Spot) -> bool {
        let mut now = lock(&self.now);
        let counts = now.awaited.is_none();
        if counts {
            now.spot = spot;
        }
        counts
    }

    /// Puts the player somewhere, whatever the game says.
    pub(crate) fn put(&self, spot: Spot, numbers: &Numbers) {
        let mut now = lock(&self.now);
        now.puts += 1;
        now.awaited = Some(now.puts);
        now.spot = spot;
        // Before the lock is let go, for the last one is to count.
        self.outbox.send(show::arrive(&spot, now.puts, numbers));
    }

    /// The game has put its player where the server wanted.
    pub(crate) fn arrived(&self, number: i32) {
        let mut now = lock(&self.now);
        now.awaited = now.awaited.filter(|awaited| *awaited != number);
    }

    pub(crate) fn is_sneaking(&self) -> bool {
        lock(&self.now).is_sneaking
    }

    pub(crate) fn sneak(&self, is_sneaking: bool) {
        lock(&self.now).is_sneaking = is_sneaking;
    }

    pub(crate) fn items(&self) -> MutexGuard<'_, Items> {
        lock(&self.items)
    }

    /// Does something with the player's items, and tells the game what came of
    /// it.
    pub(crate) fn with_items<T>(&self, numbers: &Numbers, does: impl FnOnce(&mut Items) -> T) -> T {
        let mut items = self.items();
        let done = does(&mut items);
        for (slot, stack) in items.news() {
            self.outbox.send(show::slot(slot, stack.as_ref(), numbers));
        }
        done
    }

    pub(crate) fn swing(&self, hand: u8) {
        lock(&self.now).swung = Some(hand);
    }
}

/// Everyone who plays.
#[derive(Debug, Default)]
pub(crate) struct Players {
    all: Mutex<HashMap<i32, Arc<Player>>>,
    last_id: AtomicI32,
}

impl Players {
    /// Lets someone in, and tells everybody. Whoever plays under the same name
    /// already is given back, and is out.
    pub(crate) fn join(
        &self,
        newcomer: Newcomer,
        outbox: Outbox,
        numbers: &Numbers,
    ) -> (Arc<Player>, Option<Arc<Player>>) {
        let Newcomer {
            name,
            uuid,
            spot,
            items,
            is_kept,
        } = newcomer;
        let player = Arc::new(Player {
            id: self.last_id.fetch_add(1, Ordering::Relaxed) + 1,
            uuid,
            name,
            outbox,
            now: Mutex::new(Now {
                spot,
                // That is what `arrive` is told with at first.
                awaited: Some(0),
                puts: 0,
                is_sneaking: false,
                swung: None,
            }),
            items: Mutex::new(items),
            is_kept,
        });
        let mut all = lock(&self.all);
        let old = all.values().find(|other| other.uuid == uuid).cloned();
        if let Some(old) = &old {
            all.remove(&old.id);
            tell(&all, &tell_gone(old, numbers));
        }
        all.insert(player.id, Arc::clone(&player));
        let here: Vec<_> = all.values().map(AsRef::as_ref).collect();
        player.outbox.send(tell_listed(&here, numbers));
        let news = tell_listed(&[&player], numbers);
        for other in all.values().filter(|other| other.id != player.id) {
            other.outbox.send(Arc::clone(&news));
        }
        (player, old)
    }

    /// Takes someone out, and says whether they were still in.
    pub(crate) fn leave(&self, player: &Player, numbers: &Numbers) -> bool {
        let mut all = lock(&self.all);
        let was_in = all.remove(&player.id).is_some();
        if was_in {
            tell(&all, &tell_gone(player, numbers));
        }
        was_in
    }

    pub(crate) fn tell_all(&self, frames: &Frames) {
        tell(&lock(&self.all), frames);
    }

    /// Tells all whose feet are no further from a block than `distance`.
    pub(crate) fn tell_near(&self, place: Place, distance: f64, frames: &Frames) {
        for player in lock(&self.all).values() {
            if player.spot().distance(place) <= distance {
                player.outbox.send(Arc::clone(frames));
            }
        }
    }

    pub(crate) fn find(&self, uuid: u128) -> Option<Arc<Player>> {
        let all = lock(&self.all);
        all.values().find(|player| player.uuid == uuid).cloned()
    }

    pub(crate) fn all(&self) -> Vec<Arc<Player>> {
        lock(&self.all).values().cloned().collect()
    }

    pub(crate) fn count(&self) -> usize {
        lock(&self.all).len()
    }

    pub(crate) fn names(&self) -> Vec<String> {
        let mut names: Vec<_> = lock(&self.all)
            .values()
            .map(|player| player.name.clone())
            .collect();
        names.sort_unstable();
        names
    }

    /// Looks where everyone is, right after `last`.
    pub(crate) fn moment(&self, last: &Moment, numbers: &Numbers) -> Moment {
        let all: Vec<_> = lock(&self.all).values().cloned().collect();
        let mut moment = Moment {
            tick: last.tick + 1,
            ..Moment::default()
        };
        for player in all {
            let now = {
                let mut now = lock(&player.now);
                let copy = *now;
                now.swung = None;
                copy
            };
            let column = now.spot.column();
            let old = last.seen.get(&player.id);
            let moved = old.and_then(|old| old.moved_to(&now, numbers));
            let square = moment.squares.entry(square(column)).or_default();
            square.push(player.id);
            let seen = Seen {
                player,
                spot: now.spot,
                column,
                moved,
                appears: OnceLock::new(),
                is_there: OnceLock::new(),
            };
            moment.seen.insert(seen.player.id, seen);
        }
        moment
    }
}

fn tell(all: &HashMap<i32, Arc<Player>>, frames: &Frames) {
    for player in all.values() {
        player.outbox.send(Arc::clone(frames));
    }
}

/// Puts players on the list that games show, which they have to be on to be
/// seen at all.
fn tell_listed(players: &[&Player], numbers: &Numbers) -> Frames {
    /// Adds them, and says all that there is to say of them.
    const ALL: u8 = 0xff;
    const CREATIVE: i32 = 1;
    let mut packet = packet(numbers.play_to.player_info_update);
    packet.byte(ALL);
    packet.count(players.len());
    for player in players {
        packet.raw(&player.uuid.to_be_bytes());
        packet.string(&player.name);
        // Skins and the like, which only Mojang can sign.
        packet.count(0);
        // No key to sign what they say with.
        packet.flag(false);
        packet.var(CREATIVE);
        packet.flag(true);
        // How long their connection takes.
        packet.var(0);
        // No other name to show.
        packet.flag(false);
        // All are equal in the list.
        packet.var(0);
        // Their hat is shown.
        packet.flag(true);
    }
    frame(&packet)
}

fn tell_gone(player: &Player, numbers: &Numbers) -> Frames {
    let mut packet = packet(numbers.play_to.player_info_remove);
    packet.count(1);
    packet.raw(&player.uuid.to_be_bytes());
    frame(&packet)
}

fn square(column: ColumnAt) -> (i32, i32) {
    (column.x.div_euclid(SQUARE), column.z.div_euclid(SQUARE))
}

/// Where everyone is at one tick.
#[derive(Debug, Default)]
pub(crate) struct Moment {
    pub(crate) tick: u64,
    seen: HashMap<i32, Seen>,
    squares: HashMap<(i32, i32), Vec<i32>>,
}

/// How others see a player at one tick.
#[derive(Debug)]
pub(crate) struct Seen {
    pub(crate) player: Arc<Player>,
    spot: Spot,
    column: ColumnAt,
    /// What changed since the tick before.
    pub(crate) moved: Option<Frames>,
    appears: OnceLock<Frames>,
    is_there: OnceLock<Frames>,
}

impl Moment {
    /// The players whose column is no further away than `distance`.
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
            .filter(move |seen| {
                let (x, z) = (seen.column.x - at.x, seen.column.z - at.z);
                x.abs().max(z.abs()) <= distance
            })
    }
}

impl Seen {
    fn moved_to(&self, now: &Now, numbers: &Numbers) -> Option<Frames> {
        let mut frames = Vec::new();
        let id = self.player.id;
        if now.spot != self.spot {
            let (old, new) = (self.spot.parts(), now.spot.parts());
            let step = |axis: usize| i16::try_from(new[axis] - old[axis]);
            if let (Ok(x), Ok(y), Ok(z)) = (step(0), step(1), step(2)) {
                let mut packet = packet(numbers.play_to.move_entity_pos_rot);
                packet.var(id);
                for step in [x, y, z] {
                    packet.short(step);
                }
                packet.byte(angle(now.spot.yaw));
                packet.byte(angle(now.spot.pitch));
                packet.flag(now.spot.is_on_ground);
                add(&mut frames, &packet);
            } else {
                add(&mut frames, &is_at(id, &now.spot, numbers));
            }
            add(&mut frames, &head(id, &now.spot, numbers));
        }
        if let Some(hand) = now.swung {
            let mut packet = packet(numbers.play_to.animate);
            packet.var(id);
            packet.byte(hand);
            add(&mut frames, &packet);
        }
        (!frames.is_empty()).then(|| frames.into())
    }

    /// What makes the player appear to someone who did not see them.
    pub(crate) fn appears(&self, player_type: i32, numbers: &Numbers) -> &Frames {
        self.appears.get_or_init(|| {
            let spot = &self.spot;
            let mut packet = packet(numbers.play_to.add_entity);
            packet.var(self.player.id);
            packet.raw(&self.player.uuid.to_be_bytes());
            packet.var(player_type);
            for at in [spot.x, spot.y, spot.z] {
                packet.double(at);
            }
            // Not moving, which is one byte of its own.
            packet.byte(0);
            packet.byte(angle(spot.pitch));
            packet.byte(angle(spot.yaw));
            packet.byte(angle(spot.yaw));
            // Nothing special about it.
            packet.var(0);
            let mut frames = Vec::new();
            add(&mut frames, &packet);
            frames.into()
        })
    }

    /// Where the player is, for those who missed how they got there.
    pub(crate) fn is_there(&self, numbers: &Numbers) -> &Frames {
        self.is_there.get_or_init(|| {
            let mut frames = Vec::new();
            add(&mut frames, &is_at(self.player.id, &self.spot, numbers));
            add(&mut frames, &head(self.player.id, &self.spot, numbers));
            frames.into()
        })
    }
}

fn is_at(id: i32, spot: &Spot, numbers: &Numbers) -> Vec<u8> {
    let mut packet = packet(numbers.play_to.entity_position_sync);
    packet.var(id);
    put_spot(&mut packet, spot);
    packet.flag(spot.is_on_ground);
    packet
}

fn head(id: i32, spot: &Spot, numbers: &Numbers) -> Vec<u8> {
    let mut packet = packet(numbers.play_to.rotate_head);
    packet.var(id);
    packet.byte(angle(spot.yaw));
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
