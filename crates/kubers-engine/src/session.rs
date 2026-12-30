//! One player, from the world's first column to the goodbye.

use std::collections::HashSet;
use std::io;
use std::sync::Arc;

use tokio::io::AsyncRead;

use crate::bytes::{Malformed, Put, Take};
use crate::chests::Open;
use crate::entry::{Guest, read_view};
use crate::frame::{Incoming, frame, packet};
use crate::hands::Eating;
use crate::moment::{Moment, Taken};
use crate::outbox::Outbox;
use crate::players::{Newcomer, Player};
use crate::server::Shared;
use crate::show::{self, OWN_ID};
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
/// The edge of the world.
const EDGE: f64 = 29_999_984.0;

/// Why somebody has to go.
#[derive(Debug)]
pub(crate) enum Leaving {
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

pub(crate) struct Session<'a> {
    pub(crate) shared: &'a Shared,
    pub(crate) player: Arc<Player>,
    view: View,
    /// The players and things that the game knows of.
    seen: HashSet<i32>,
    pub(crate) tick: u64,
    /// The tick of the last sign of life that was asked for, until it comes.
    asked: Option<u64>,
    /// Packets that came in this second.
    packets: u32,
    owed: u32,
    /// The same for what is thrown away.
    pub(crate) thrown: u32,
    /// What the player is eating.
    pub(crate) eating: Option<Eating>,
    /// The screen that they have open.
    pub(crate) open: Option<Open>,
    /// How many they have opened.
    pub(crate) windows: i32,
    /// The tick when they last hit something.
    pub(crate) struck: u64,
    /// The tick when they last walked over a block.
    walked: u64,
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
    let known = shared.know(uuid, &name);
    let is_kept = known.is_some();
    let known = known.unwrap_or_default();
    let spot = known.spot.unwrap_or(shared.spawn);
    let carried = show::items(&known.items, numbers);
    let (player, old) = shared.players.join(
        Newcomer {
            id: shared.ids.next(),
            name,
            uuid,
            spot,
            items: known.items,
            is_kept,
        },
        outbox,
        numbers,
    );
    if let Some(old) = old {
        old.outbox
            .send(shared.goodbye("You came in from somewhere else"));
        old.outbox.close();
    }
    shared
        .players
        .tell_all(&shared.say(&format!("{} joined the game", player.name)));
    player.outbox.send(show::arrive(&spot, 0, numbers));
    player.outbox.send(carried);
    shared.mods.joined(&player, shared.settings.note);

    let mut session = Session {
        shared,
        view: View::new(view, shared),
        player,
        seen: HashSet::new(),
        tick: 0,
        asked: None,
        packets: 0,
        owed: 0,
        thrown: 0,
        eating: None,
        open: None,
        windows: 0,
        struck: 0,
        walked: 0,
    };
    let leaving = loop {
        let done = tokio::select! {
            packet = from.next() => match packet {
                Ok(packet) => session.hear(&packet).await,
                Err(error) => Err(Leaving::Gone(error)),
            },
            changed = moments.changed() => {
                if changed.is_err() {
                    break Leaving::Sent("The server is closing");
                }
                let moment = Arc::clone(&moments.borrow_and_update());
                session.live(&moment).await
            }
            () = session.player.outbox.over() => {
                Err(Leaving::Gone(io::ErrorKind::TimedOut.into()))
            }
        };
        if let Err(leaving) = done {
            break leaving;
        }
    };

    session.close_chest();
    session.view.close(session.player.id, shared);
    // While still in, so that coming back at once finds it.
    tokio::task::block_in_place(|| shared.keep(&session.player));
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
    time.long(shared.world.now().cast_signed());
    time.count(1);
    time.var(shared.clock);
    // From there on it goes by itself.
    time.var(shared.world.time_of_day());
    time.float(0.0);
    time.float(1.0);
    outbox.send(frame(&time));

    let mut event = packet(to_player.game_event);
    event.byte(COLUMNS_COME);
    event.float(0.0);
    outbox.send(frame(&event));

    let commands = &shared.mods.commands;
    if let Some(text) = shared
        .catalog
        .known("command_argument_type", "brigadier:string")
        .filter(|_| !commands.is_empty())
    {
        let names = commands.iter().map(|command| command.name.as_str());
        outbox.send(show::commands(names, text, &shared.catalog.numbers));
    }
}

impl Session<'_> {
    /// Does what has to be done every tick.
    async fn live(&mut self, moment: &Moment) -> Result<(), Leaving> {
        self.tick += 1;
        self.owed = self.owed.saturating_sub(1);
        self.thrown = self.thrown.saturating_sub(1);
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
        self.open_wanted();
        self.watch_chest();
        self.eat().await;
        Ok(())
    }

    /// Tells the game what the players and things nearby did, all in one go.
    fn look_around(&mut self, moment: &Moment) {
        let numbers = &self.shared.catalog.numbers;
        let missed_some = self.view.missed(moment.tick);
        let mut frames = Vec::new();
        let mut here = HashSet::with_capacity(self.seen.len());
        for other in moment.around(self.player.spot().column(), self.view.distance()) {
            let id = other.body.id;
            if id == self.player.id {
                continue;
            }
            here.insert(id);
            if !self.seen.contains(&id) {
                frames.extend_from_slice(other.appears(numbers));
            } else if missed_some {
                frames.extend_from_slice(other.is_there(numbers));
            } else if let Some(moved) = &other.moved {
                frames.extend_from_slice(moved);
            }
            if let Some(Taken { by, count }) = other.taken {
                let mut packet = packet(numbers.play_to.take_item_entity);
                packet.var(id);
                packet.var(if by == self.player.id { OWN_ID } else { by });
                packet.var(count);
                crate::frame::add(&mut frames, &packet);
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
    async fn hear(&mut self, packet: &[u8]) -> Result<(), Leaving> {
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
            self.player.arrived(packet.var()?);
        } else if id == from_player.keep_alive {
            let answer = packet.long()?.cast_unsigned();
            self.asked = self.asked.filter(|asked| *asked != answer);
        } else if id == from_player.chunk_batch_received {
            self.view.received(packet.float()?);
        } else if id == from_player.client_information {
            self.view.look(read_view(&mut packet)?, self.shared);
        } else if id == from_player.player_action {
            self.act(&mut packet).await?;
        } else if id == from_player.use_item_on {
            self.use_on(&mut packet).await?;
        } else if id == from_player.attack {
            self.attack(&mut packet).await?;
        } else if id == from_player.interact {
            self.interact(&mut packet).await?;
        } else if id == from_player.use_item {
            self.use_item(&mut packet).await?;
        } else if id == from_player.player_input {
            const SNEAKS: u8 = 32;
            self.player.sneak(packet.byte()? & SNEAKS != 0);
        } else if id == from_player.player_abilities {
            const FLIES: u8 = 2;
            self.player.fly(packet.byte()? & FLIES != 0);
        } else if id == from_player.chat_command {
            // As long as Java lets any text be.
            self.command(packet.string(32_767)?).await?;
        } else if id == from_player.set_carried_item {
            self.player.items().hold(packet.short()?)?;
            self.eating = None;
        } else if id == from_player.set_creative_mode_slot {
            let check = |stack| self.shared.catalog.check(&stack);
            let thrown = self.player.items().hear(&mut packet, check)?;
            self.throw(thrown);
        } else if id == from_player.container_click {
            self.click(&mut packet)?;
        } else if id == from_player.container_button_click {
            self.press(&mut packet).await?;
        } else if id == from_player.container_close {
            let window = packet.var()?;
            if self.open.as_ref().is_some_and(|open| open.window == window) {
                self.close_chest();
            }
        } else if id == from_player.swing {
            const OTHER: u8 = 3;
            self.player
                .swing(if packet.var()? == 0 { 0 } else { OTHER });
        } else if id == from_player.chat {
            self.talk(packet.string(256)?).await?;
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
        if self.player.go(spot) && moves && spot.is_on_ground {
            self.walk();
        }
        Ok(())
    }

    /// Tells the mod whose block the player walks over, at most once in a tick.
    fn walk(&mut self) {
        let shared = self.shared;
        if shared.mods.is_empty() || self.walked == self.tick {
            return;
        }
        self.walked = self.tick;
        let mut below = self.player.spot();
        // Just inside of what they stand on.
        below.y -= 1.0e-5;
        let place = below.place();
        if let Some(state) = shared.world.get_seen(place) {
            let block = shared.catalog.states.block(state);
            let note = shared.settings.note;
            shared.mods.stepped_on(block, place, &self.player, note);
        }
    }

    /// Counts what a player says, and refuses it when that is too much or could
    /// pass for something else.
    fn weigh(&mut self, text: &str) -> Result<(), Leaving> {
        self.owed += LINE;
        if self.owed > TALKATIVE {
            return Err(Leaving::Sent("You wrote too much at once"));
        }
        if text.contains(|letter: char| letter.is_control() || letter == '§') {
            return Err(Malformed.into());
        }
        Ok(())
    }

    async fn talk(&mut self, text: &str) -> Result<(), Leaving> {
        self.weigh(text)?;
        let Some(text) = self.shared.mods.hear(text, &self.player).await else {
            return Ok(());
        };
        let line = format!("<{}> {text}", self.player.name);
        self.shared.players.tell_all(&self.shared.say(&line));
        Ok(())
    }

    /// Does what the player wrote after a slash.
    async fn command(&mut self, line: &str) -> Result<(), Leaving> {
        self.weigh(line)?;
        let (name, words) = line.split_once(' ').unwrap_or((line, ""));
        let mods = &self.shared.mods;
        let refusal = match mods.commands.iter().find(|command| command.name == name) {
            None => "There is no such command",
            Some(command) if command.is_for_operators => {
                "Only operators may use this command, and this server has none yet"
            }
            Some(command) => {
                mods.command(command, words, &self.player).await;
                return Ok(());
            }
        };
        self.player.outbox.send(self.shared.say(refusal));
        Ok(())
    }
}
