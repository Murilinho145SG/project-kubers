//! One player, from the world's first column to the goodbye.

use std::collections::HashSet;
use std::io;
use std::sync::Arc;

use tokio::io::AsyncRead;

use crate::bytes::{Malformed, Place, Put, Take};
use crate::chunk::State;
use crate::entry::{Guest, read_view};
use crate::frame::{Frames, Incoming, frame, packet};
use crate::outbox::Outbox;
use crate::players::{Moment, Player, Spot, put_spot};
use crate::server::Shared;
use crate::view::View;

/// Ticks from one sign of life to the next, and until one is given up on.
const ALIVE: u64 = 20 * 15;
/// How many packets a game may send in a second. The game's own come nowhere
/// near.
const PACKETS: u32 = 2000;
/// How many ticks of silence each line in the chat costs, and how many may be
/// owed.
const LINE: u32 = 20;
const TALKATIVE: u32 = 200;
/// How far away a block may be that a player reaches, with some to spare for a
/// slow connection.
const REACH: f64 = 7.0;
/// The edge of the world.
const EDGE: f64 = 29_999_984.0;
/// The first of the nine slots in the hand, among all slots.
const HANDS: i16 = 36;
const OTHER_HAND: usize = 9;

/// Why somebody has to go.
#[derive(Debug)]
enum Leaving {
    /// They went by themselves.
    Gone(io::Error),
    /// The server sends them home.
    Sent(&'static str),
}

impl From<Malformed> for Leaving {
    fn from(_: Malformed) -> Self {
        Self::Sent("Your game sent something that makes no sense")
    }
}

struct Session<'a> {
    shared: &'a Shared,
    player: Arc<Player>,
    view: View,
    /// The players that the game knows of.
    seen: HashSet<i32>,
    tick: u64,
    /// The tick of the last sign of life that was asked for, until it comes.
    asked: Option<u64>,
    /// Packets that came in this second.
    packets: u32,
    owed: u32,
    /// Whether the game knows where its player is. Until then what it says of
    /// that is not true.
    has_arrived: bool,
    /// The items in the hand and in the other one.
    items: [Option<State>; 10],
    held: usize,
}

/// Plays, until the player leaves or has to.
pub(crate) async fn play<R: AsyncRead + Unpin>(
    guest: Guest,
    from: &mut Incoming<R>,
    outbox: Outbox,
    shared: &Shared,
) -> io::Result<()> {
    let numbers = &shared.catalog.numbers;
    // Before the player is on any list, so that this comes first.
    welcome(&outbox, shared);
    let mut moments = shared.moments();
    let Guest { name, uuid, view } = guest;
    let (player, old) = shared
        .players
        .join(name, uuid, outbox, shared.spawn, numbers);
    if let Some(old) = old {
        old.outbox
            .send(shared.goodbye("You came in from somewhere else"));
        old.outbox.close();
    }
    shared
        .players
        .tell_all(&shared.say(&format!("{} joined the game", player.name)));
    player.outbox.send(arrive(&shared.spawn, shared));

    let mut session = Session {
        shared,
        view: View::new(view, shared),
        player,
        seen: HashSet::new(),
        tick: 0,
        asked: None,
        packets: 0,
        owed: 0,
        has_arrived: false,
        items: [None; 10],
        held: 0,
    };
    let leaving = loop {
        let done = tokio::select! {
            packet = from.next() => match packet {
                Ok(packet) => session.hear(&packet),
                Err(error) => Err(Leaving::Gone(error)),
            },
            changed = moments.changed() => {
                if changed.is_err() {
                    break Leaving::Sent("The server is closing");
                }
                let moment = Arc::clone(&moments.borrow_and_update());
                session.live(&moment)
            }
            () = session.player.outbox.over() => {
                Err(Leaving::Gone(io::ErrorKind::TimedOut.into()))
            }
        };
        if let Err(leaving) = done {
            break leaving;
        }
    };

    session.view.close(session.player.id, shared);
    if shared.players.leave(&session.player, numbers) {
        let news = shared.say(&format!("{} left the game", session.player.name));
        shared.players.tell_all(&news);
    }
    match leaving {
        Leaving::Gone(error) => Err(error),
        Leaving::Sent(reason) => {
            session.player.outbox.send(shared.goodbye(reason));
            Ok(())
        }
    }
}

/// What a game needs to know to open the world.
fn welcome(outbox: &Outbox, shared: &Shared) {
    const CREATIVE: u8 = 1;
    const NONE: u8 = 0xff;
    /// Cannot be hurt, may fly, and breaks blocks at once.
    const ABILITIES: u8 = 1 | 4 | 8;
    const WORLD: &str = "minecraft:overworld";
    /// The event that the first columns are about to come.
    const COLUMNS_COME: u8 = 13;
    let to_player = &shared.catalog.numbers.play_to;
    let settings = &shared.settings;

    let mut login = packet(to_player.login);
    // Its own number is always the same for the game itself. Others know the
    // player by another.
    login.int(OWN_ID);
    login.flag(false);
    login.count(1);
    login.string(WORLD);
    login.count(settings.most_players);
    login.var(settings.view_distance);
    login.var(settings.view_distance);
    login.flag(false);
    login.flag(true);
    login.flag(false);
    login.var(shared.dimension_type);
    login.string(WORLD);
    // The seed, which only matters for how biomes blend.
    login.long(0);
    login.byte(CREATIVE);
    login.byte(NONE);
    login.flag(false);
    // Flat, by which the horizon is lower.
    login.flag(true);
    // Never died, and no portal.
    login.flag(false);
    login.var(0);
    // The sea is below the world.
    login.var(crate::chunk::BOTTOM + 1);
    login.flag(false);
    outbox.send(frame(&login));

    let mut abilities = packet(to_player.player_abilities);
    abilities.byte(ABILITIES);
    abilities.float(0.05);
    abilities.float(0.1);
    outbox.send(frame(&abilities));

    let mut spawn = packet(to_player.set_default_spawn_position);
    spawn.string(WORLD);
    spawn.place(shared.spawn.place());
    spawn.float(0.0);
    spawn.float(0.0);
    outbox.send(frame(&spawn));

    let mut time = packet(to_player.set_time);
    time.long(0);
    time.count(1);
    time.var(shared.clock);
    // Noon, and going on from there.
    time.var(6000);
    time.float(0.0);
    time.float(1.0);
    outbox.send(frame(&time));

    let mut event = packet(to_player.game_event);
    event.byte(COLUMNS_COME);
    event.float(0.0);
    outbox.send(frame(&event));
}

/// What a game calls its own player.
const OWN_ID: i32 = 0;

/// Puts the player somewhere.
fn arrive(spot: &Spot, shared: &Shared) -> Frames {
    let mut packet = packet(shared.catalog.numbers.play_to.player_position);
    packet.var(OWN_ID);
    put_spot(&mut packet, spot);
    // All of it as it is, and none added to where they were.
    packet.int(0);
    frame(&packet)
}

impl Session<'_> {
    /// Does what has to be done every tick.
    fn live(&mut self, moment: &Moment) -> Result<(), Leaving> {
        self.tick += 1;
        self.owed = self.owed.saturating_sub(1);
        if self.tick.is_multiple_of(20) {
            self.packets = 0;
        }
        if self.tick.is_multiple_of(ALIVE) {
            if self.asked.is_some() {
                return Err(Leaving::Sent("Your game did not answer for too long"));
            }
            let mut packet = packet(self.shared.catalog.numbers.play_to.keep_alive);
            packet.long(self.tick.cast_signed());
            self.player.outbox.send(frame(&packet));
            self.asked = Some(self.tick);
        }
        self.view.follow(&self.player, self.shared);
        self.look_around(moment);
        Ok(())
    }

    /// Tells the game what the players nearby did, all in one go.
    fn look_around(&mut self, moment: &Moment) {
        let numbers = &self.shared.catalog.numbers;
        let missed_some = self.view.missed(moment.tick);
        let mut frames = Vec::new();
        let mut here = HashSet::with_capacity(self.seen.len());
        for other in moment.around(self.player.spot().column(), self.view.distance()) {
            let id = other.player.id;
            if id == self.player.id {
                continue;
            }
            here.insert(id);
            if !self.seen.contains(&id) {
                frames.extend_from_slice(other.appears(self.shared.player_type, numbers));
            } else if missed_some {
                frames.extend_from_slice(other.is_there(numbers));
            } else if let Some(moved) = &other.moved {
                frames.extend_from_slice(moved);
            }
        }
        let gone: Vec<_> = self.seen.difference(&here).copied().collect();
        if !gone.is_empty() {
            let mut packet = packet(numbers.play_to.remove_entities);
            packet.count(gone.len());
            for id in gone {
                packet.var(id);
            }
            crate::frame::add(&mut frames, &packet);
        }
        self.seen = here;
        if !frames.is_empty() {
            self.player.outbox.send(frames.into());
        }
    }

    /// Does what a packet from the game says.
    fn hear(&mut self, packet: &[u8]) -> Result<(), Leaving> {
        self.packets += 1;
        if self.packets > PACKETS {
            return Err(Leaving::Sent("Your game sends too much"));
        }
        let from_player = &self.shared.catalog.numbers.play_from;
        let mut packet = Take(packet);
        let id = packet.var()?;
        if id == from_player.move_player_pos_rot {
            self.go(&mut packet, true, true)?;
        } else if id == from_player.move_player_pos {
            self.go(&mut packet, true, false)?;
        } else if id == from_player.move_player_rot {
            self.go(&mut packet, false, true)?;
        } else if id == from_player.accept_teleportation {
            self.has_arrived = true;
        } else if id == from_player.keep_alive {
            let answer = packet.long()?.cast_unsigned();
            self.asked = self.asked.filter(|asked| *asked != answer);
        } else if id == from_player.chunk_batch_received {
            self.view.received(packet.float()?);
        } else if id == from_player.client_information {
            self.view.look(read_view(&mut packet)?, self.shared);
        } else if id == from_player.player_action {
            self.dig(&mut packet)?;
        } else if id == from_player.use_item_on {
            self.build(&mut packet)?;
        } else if id == from_player.set_carried_item {
            let slot = usize::try_from(packet.short()?).map_err(|_| Malformed)?;
            self.held = Some(slot).filter(|slot| *slot < 9).ok_or(Malformed)?;
        } else if id == from_player.set_creative_mode_slot {
            self.take_item(&mut packet)?;
        } else if id == from_player.swing {
            const OTHER: u8 = 3;
            self.player
                .swing(if packet.var()? == 0 { 0 } else { OTHER });
        } else if id == from_player.chat {
            self.talk(packet.string(256)?)?;
        }
        Ok(())
    }

    fn go(&mut self, packet: &mut Take<'_>, moves: bool, turns: bool) -> Result<(), Leaving> {
        let mut spot = self.player.spot();
        if moves {
            (spot.x, spot.y, spot.z) = (packet.double()?, packet.double()?, packet.double()?);
            let is_inside = |at: &f64| (-EDGE..=EDGE).contains(at);
            if ![spot.x, spot.y, spot.z].iter().all(is_inside) {
                return Err(Malformed.into());
            }
        }
        if turns {
            (spot.yaw, spot.pitch) = (packet.float()?, packet.float()?);
        }
        spot.is_on_ground = packet.byte()? & 1 != 0;
        if self.has_arrived {
            self.player.go(spot);
        }
        Ok(())
    }

    fn talk(&mut self, text: &str) -> Result<(), Leaving> {
        self.owed += LINE;
        if self.owed > TALKATIVE {
            return Err(Leaving::Sent("You wrote too much at once"));
        }
        if text.contains(|letter: char| letter.is_control() || letter == '§') {
            return Err(Malformed.into());
        }
        let line = format!("<{}> {text}", self.player.name);
        self.shared.players.tell_all(&self.shared.say(&line));
        Ok(())
    }

    /// Remembers what a player took from the list of all items.
    fn take_item(&mut self, packet: &mut Take<'_>) -> Result<(), Malformed> {
        let slot = packet.short()? - HANDS;
        let count = packet.var()?;
        let item = if count > 0 {
            self.shared.catalog.placed_by(packet.var()?)
        } else {
            None
        };
        // Slots that hold no hand's items do not matter yet.
        if let Some(kept) = usize::try_from(slot)
            .ok()
            .and_then(|slot| self.items.get_mut(slot))
        {
            *kept = item;
        }
        Ok(())
    }

    fn dig(&mut self, packet: &mut Take<'_>) -> Result<(), Malformed> {
        /// What a game says when a player begins with a block, which is all
        /// that it takes here, gives up on it and is done with it.
        const BEGINS: i32 = 0;
        const DIGS: std::ops::RangeInclusive<i32> = 0..=2;
        let action = packet.var()?;
        let place = packet.place()?;
        packet.byte()?;
        let number = packet.var()?;
        if DIGS.contains(&action) {
            let is_done = action == BEGINS
                && self.reaches(place)
                && self.shared.world.change(place, |_| Some(0));
            self.answer(number, (!is_done).then_some(place));
        }
        Ok(())
    }

    fn build(&mut self, packet: &mut Take<'_>) -> Result<(), Malformed> {
        let is_other_hand = packet.var()? != 0;
        let against = packet.place()?;
        let side = packet.var()?;
        for _ in 0..3 {
            packet.float()?;
        }
        packet.flag()?;
        packet.flag()?;
        let number = packet.var()?;
        let Place { x, y, z } = against;
        let place = match side {
            0 => Place { x, y: y - 1, z },
            1 => Place { x, y: y + 1, z },
            2 => Place { x, y, z: z - 1 },
            3 => Place { x, y, z: z + 1 },
            4 => Place { x: x - 1, y, z },
            5 => Place { x: x + 1, y, z },
            _ => return Err(Malformed),
        };
        let held = if is_other_hand { OTHER_HAND } else { self.held };
        let is_done = self.items[held].is_some_and(|block| {
            let catalog = &self.shared.catalog;
            let is_free = |state| state == 0 || catalog.states.is_fluid(state);
            // Only what the player sees is there to build on.
            self.reaches(against)
                && self.shared.world.get(against).is_some_and(|it| it != 0)
                && self
                    .shared
                    .world
                    .change(place, |old| is_free(old).then_some(block))
        });
        self.answer(number, (!is_done).then_some(place));
        Ok(())
    }

    fn reaches(&self, place: Place) -> bool {
        const EYES: f64 = 1.62;
        let spot = self.player.spot();
        let far = |from: f64, to: i32| from - (f64::from(to) + 0.5);
        let (x, y, z) = (
            far(spot.x, place.x),
            far(spot.y + EYES, place.y),
            far(spot.z, place.z),
        );
        x * x + y * y + z * z <= REACH * REACH
    }

    /// Tells the game that the server is done with what it did, and what is
    /// there really when that came to nothing.
    fn answer(&self, number: i32, undone: Option<Place>) {
        let world = &self.shared.world;
        if let Some((place, state)) = undone.and_then(|place| Some((place, world.get(place)?))) {
            self.player.outbox.send(world.tell_block(place, state));
        }
        let mut packet = packet(self.shared.catalog.numbers.play_to.block_changed_ack);
        packet.var(number);
        self.player.outbox.send(frame(&packet));
    }
}
