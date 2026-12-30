//! Which part of the world a player's game has.

use std::collections::HashSet;

use crate::bytes::Put;
use crate::frame::{frame, packet};
use crate::players::Player;
use crate::server::Shared;
use crate::world::ColumnAt;

/// How many columns a game gets in a tick before it says how many it wants.
const FIRST: f32 = 9.0;
/// The most that it gets, whatever it says.
const MOST: f32 = 64.0;
/// How many batches may be on their way.
const BATCHES: u32 = 10;

#[derive(Debug)]
pub(crate) struct View {
    distance: i32,
    centre: Option<ColumnAt>,
    has: HashSet<ColumnAt>,
    /// Those that the game is still to get, the nearest last.
    lacks: Vec<ColumnAt>,
    /// How many the game wants in a tick, and how many of these are left over.
    pace: f32,
    allowed: f32,
    /// Batches on their way, and how many may be. That is one until the first
    /// has arrived.
    on_way: u32,
    most_on_way: u32,
    last_tick: Option<u64>,
}

impl View {
    pub(crate) fn new(wanted: i32, shared: &Shared) -> Self {
        Self {
            distance: wanted.clamp(2, shared.settings.view_distance),
            centre: None,
            has: HashSet::new(),
            lacks: Vec::new(),
            pace: FIRST,
            allowed: 0.0,
            on_way: 0,
            most_on_way: 1,
            last_tick: None,
        }
    }

    pub(crate) fn distance(&self) -> i32 {
        self.distance
    }

    /// Whether there were ticks that the player was not told of.
    pub(crate) fn missed(&mut self, tick: u64) -> bool {
        let last = self.last_tick.replace(tick);
        last.is_some_and(|last| last + 1 != tick)
    }

    /// The player wants to see that far.
    pub(crate) fn look(&mut self, wanted: i32, shared: &Shared) {
        self.distance = wanted.clamp(2, shared.settings.view_distance);
        // Looked at anew with the next tick.
        self.centre = None;
    }

    /// A batch has arrived, and the game says how many it wants in a tick.
    pub(crate) fn received(&mut self, pace: f32) {
        self.pace = pace.clamp(0.01, MOST);
        self.on_way = self.on_way.saturating_sub(1);
        self.most_on_way = BATCHES;
    }

    /// Goes along with the player, and sends what the game can take.
    pub(crate) fn follow(&mut self, player: &Player, shared: &Shared) {
        let centre = player.spot().column();
        if self.centre != Some(centre) {
            self.centre = Some(centre);
            self.turn_to(centre, player, shared);
        }
        self.allowed = (self.allowed + self.pace).min(self.pace.max(1.0));
        if self.lacks.is_empty() || self.on_way >= self.most_on_way || self.allowed < 1.0 {
            return;
        }
        let to_player = &shared.catalog.numbers.play_to;
        player
            .outbox
            .send(frame(&packet(to_player.chunk_batch_start)));
        let mut sent = 0;
        while self.allowed >= 1.0
            && let Some(at) = self.lacks.pop()
        {
            self.allowed -= 1.0;
            shared.world.show(at, player.id, &player.outbox);
            // Only once it is seen, or it could be let go of again.
            shared.ground.open(at, &shared.catalog);
            shared.mobs.open(at, &shared.catalog);
            self.has.insert(at);
            sent += 1;
        }
        let mut done = packet(to_player.chunk_batch_finished);
        done.var(sent);
        player.outbox.send(frame(&done));
        self.on_way += 1;
    }

    fn turn_to(&mut self, centre: ColumnAt, player: &Player, shared: &Shared) {
        let to_player = &shared.catalog.numbers.play_to;
        let mut packet_of_centre = packet(to_player.set_chunk_cache_center);
        packet_of_centre.var(centre.x);
        packet_of_centre.var(centre.z);
        player.outbox.send(frame(&packet_of_centre));

        // One more than is seen, which the game needs to draw the last ones.
        let distance = self.distance + 1;
        let is_near = |at: &ColumnAt| {
            (at.x - centre.x).abs() <= distance && (at.z - centre.z).abs() <= distance
        };
        for at in self.has.extract_if(|at| !is_near(at)) {
            shared.world.hide(at, player.id);
            let mut forget = packet(to_player.forget_level_chunk);
            // Both in one number, the second of them first.
            forget.int(at.z);
            forget.int(at.x);
            player.outbox.send(frame(&forget));
        }
        self.lacks = (centre.x - distance..=centre.x + distance)
            .flat_map(|x| {
                (centre.z - distance..=centre.z + distance).map(move |z| ColumnAt { x, z })
            })
            .filter(|at| !self.has.contains(at))
            .collect();
        self.lacks.sort_by_key(|at| {
            let (x, z) = (at.x - centre.x, at.z - centre.z);
            std::cmp::Reverse(x * x + z * z)
        });
    }

    /// The player is gone.
    pub(crate) fn close(&mut self, player: i32, shared: &Shared) {
        for at in self.has.drain() {
            shared.world.hide(at, player);
        }
    }
}
