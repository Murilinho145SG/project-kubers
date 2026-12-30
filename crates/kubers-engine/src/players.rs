//! Who is in the world, and where.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::bytes::{Place, Put};
use crate::frame::{Frames, frame, packet};
use crate::items::Items;
use crate::numbers::Numbers;
use crate::outbox::Outbox;
use crate::screens::Wanted;
use crate::show;
use crate::world::ColumnAt;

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
    pub(crate) fn parts(&self) -> [i64; 3] {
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
pub(crate) fn whole(at: f64) -> i32 {
    at.floor() as i32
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
    /// The screen that a mod wants them to see.
    wanted: Mutex<Option<Wanted>>,
    /// Whether the world is to remember them, which it is not when what it has of
    /// them cannot be read.
    pub(crate) is_kept: bool,
}

/// Someone who comes in.
#[derive(Debug)]
pub(crate) struct Newcomer {
    /// The number that nothing else in the world has.
    pub(crate) id: i32,
    pub(crate) name: String,
    pub(crate) uuid: u128,
    pub(crate) spot: Spot,
    pub(crate) items: Items,
    pub(crate) is_kept: bool,
}

/// What a player is doing.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Now {
    pub(crate) spot: Spot,
    /// What the game says once it has put its player where the server wants, until
    /// it does. What it says before of where that is counts for nothing.
    awaited: Option<i32>,
    /// How often it was asked to.
    puts: i32,
    is_sneaking: bool,
    is_flying: bool,
    /// The hand that moved since the last tick, as the game numbers it.
    pub(crate) swung: Option<u8>,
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

    pub(crate) fn is_flying(&self) -> bool {
        lock(&self.now).is_flying
    }

    pub(crate) fn fly(&self, is_flying: bool) {
        lock(&self.now).is_flying = is_flying;
    }

    /// Where the eyes are, which is lower for those who sneak.
    pub(crate) fn eyes(&self) -> [f64; 3] {
        let now = lock(&self.now);
        let high = if now.is_sneaking { 1.27 } else { 1.62 };
        [now.spot.x, now.spot.y + high, now.spot.z]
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
            self.outbox
                .send(show::slot([0, 0], slot, stack.as_ref(), numbers));
        }
        done
    }

    /// Has the player see a screen, as soon as their task gets to it.
    pub(crate) fn want(&self, screen: Wanted) {
        *lock(&self.wanted) = Some(screen);
    }

    pub(crate) fn take_wanted(&self) -> Option<Wanted> {
        lock(&self.wanted).take()
    }

    pub(crate) fn swing(&self, hand: u8) {
        lock(&self.now).swung = Some(hand);
    }
}

/// Everyone who plays.
#[derive(Debug, Default)]
pub(crate) struct Players {
    all: Mutex<HashMap<i32, Arc<Player>>>,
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
            id,
            name,
            uuid,
            spot,
            items,
            is_kept,
        } = newcomer;
        let player = Arc::new(Player {
            id,
            uuid,
            name,
            outbox,
            now: Mutex::new(Now {
                spot,
                // That is what `arrive` is told with at first.
                awaited: Some(0),
                puts: 0,
                is_sneaking: false,
                is_flying: false,
                swung: None,
            }),
            items: Mutex::new(items),
            wanted: Mutex::default(),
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

    /// Looks where everyone is. What their hands did is told only once.
    pub(crate) fn look(&self) -> Vec<(Arc<Player>, Now)> {
        let look = |player: Arc<Player>| {
            let mut now = lock(&player.now);
            let copy = *now;
            now.swung = None;
            drop(now);
            (player, copy)
        };
        self.all().into_iter().map(look).collect()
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
