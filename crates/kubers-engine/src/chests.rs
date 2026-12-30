//! What players do with blocks that hold items: open them, and move things about
//! in them. The server decides what comes of each click, by the same rules as the
//! game, and tells it only where the two differ.

use std::collections::HashMap;
use std::sync::Arc;

use crate::bytes::{Malformed, Place, Take};
use crate::frame::Frames;
use crate::hands::REACH;
use crate::holder::{Chest, Kind, with_slots};
use crate::items::{Items, OTHER_HAND};
use crate::menu::{Click, Drag, Menu, Rules, carried_slots};
use crate::placing::other_half;
use crate::screens::Face;
use crate::server::Shared;
use crate::session::Session;
use crate::show::{self, Of};
use crate::stack::Stack;

/// How much further than they reach players may go from what they have open.
const FURTHER: f64 = 4.0;
/// How far the lid is seen and its sound heard.
const SEEN: f64 = 64.0;
const HEARD: f64 = 16.0;
/// Of how many bytes a stack is sent in a packet of its own. All together could
/// be too long for one.
const HEAVY: usize = 1024;

/// What a game takes something for: the item, how many, and how much is special
/// about it.
type Claim = Option<(i32, i32, [usize; 2])>;

/// A screen that a player has open.
#[derive(Debug)]
pub(crate) struct Open {
    pub(crate) window: i32,
    /// None when it belongs to no block.
    pub(crate) chests: Vec<Arc<Chest>>,
    /// What a screen of a mod shows besides slots.
    pub(crate) face: Option<Face>,
    /// Grows with all that the game is told, and the game says what it was told
    /// last.
    state: i32,
    drag: Drag,
    /// What the game has in the slots and on the mouse.
    slots: Vec<Option<Stack>>,
    carried: Option<Stack>,
}

/// How many slots of the same screen a game may say something of.
const MOST_CLAIMS: i32 = 128;
const MOST_SPECIAL: i32 = 256;

fn count(packet: &mut Take<'_>, most: i32) -> Result<usize, Malformed> {
    let count = Some(packet.var()?).filter(|count| *count <= most);
    count
        .and_then(|count| usize::try_from(count).ok())
        .ok_or(Malformed)
}

fn claim(packet: &mut Take<'_>) -> Result<Claim, Malformed> {
    if !packet.flag()? {
        return Ok(None);
    }
    let (item, many) = (packet.var()?, packet.var()?);
    let added = count(packet, MOST_SPECIAL)?;
    for _ in 0..added {
        packet.var()?;
        // Made of what is special, in a way that only the game knows.
        packet.int()?;
    }
    let gone = count(packet, MOST_SPECIAL)?;
    for _ in 0..gone {
        packet.var()?;
    }
    Ok(Some((item, many, [added, gone])))
}

fn is_true(claim: Claim, stack: Option<&Stack>) -> bool {
    match (claim, stack) {
        (None, None) => true,
        (Some((item, count, special)), Some(stack)) => stack.is_as_told(item, count, special),
        _ => false,
    }
}

impl Shared {
    /// The block that holds items at a place, or both halves of a large chest in
    /// their order. None is there if it holds none.
    pub(crate) fn chests_at(&self, place: Place) -> Vec<Arc<Chest>> {
        let states = &self.catalog.states;
        let Some(chest) = self.world.chest(place) else {
            return Vec::new();
        };
        let look = |place| self.world.get(place);
        let other = look(place).and_then(|state| {
            let (other, half) = other_half(place, state, states)?;
            // It has to be the other half of this very one.
            let (back, _) = other_half(other, look(other)?, states)?;
            let is_its = back == place && states.block(look(other)?) == states.block(state);
            is_its.then(|| Some((self.world.chest(other)?, half)))?
        });
        match other {
            Some((other, "right")) => vec![other, chest],
            Some((other, _)) => vec![chest, other],
            None => vec![chest],
        }
    }

    /// Takes in that what is in a block is another now, by anybody but its own
    /// mod.
    pub(crate) fn note_filled(&self, chest: &Chest) {
        self.world.note_change(chest.place);
        if chest.holder.as_machine().is_some() {
            self.mods.filled(chest.place);
        }
    }

    /// Opens or closes the lid, once somebody more or less looks into it.
    fn move_lid(&self, chests: &[Arc<Chest>], opens: bool) {
        const OPEN: &str = "open";
        let (catalog, numbers) = (&self.catalog, &self.catalog.numbers);
        let mut viewers = 0;
        for chest in chests {
            viewers = chest.look(opens);
            let there = self.world.get(chest.place);
            let there = there.filter(|it| catalog.states.holder(*it) == Some(&chest.holder));
            let (Some(there), Some(_)) = (there, chest.holder.sounds()) else {
                // Without a lid, or gone.
                return;
            };
            if catalog.states.property(there, OPEN).is_some() {
                let is_open = if viewers == 0 { "false" } else { "true" };
                self.change(chest.place, 0, |it| catalog.states.with(it, OPEN, is_open));
            } else {
                let block = catalog.states.block(there);
                let block = catalog.blocks.iter().position(|name| name == block);
                let block = block.and_then(|block| i32::try_from(block).ok());
                let lid = show::lid(chest.place, viewers, block.unwrap_or_default(), numbers);
                self.players.tell_near(chest.place, SEEN, &lid);
            }
        }
        if let [chest, ..] = chests
            && viewers == u8::from(opens)
            && let Some(sounds) = chest.holder.sounds()
            && let Some(sound) = catalog.known("sound_event", sounds[usize::from(!opens)])
        {
            let sound = show::sound(chest.place, sound, Of::Blocks, numbers);
            self.players.tell_near(chest.place, HEARD, &sound);
        }
    }
}

/// All slots of a screen, and what the player has besides.
fn menu(mut slots: Vec<Option<Stack>>, items: &Items, shows_carried: bool) -> Menu {
    let own = slots.len();
    if shows_carried {
        slots.extend(carried_slots().map(|slot| items.get(slot).cloned()));
    }
    Menu {
        slots,
        own,
        carried: items.carried.clone(),
        other_hand: items.get(OTHER_HAND).cloned(),
    }
}

impl Open {
    fn shows_carried(&self) -> bool {
        let face = self.face.as_ref();
        face.is_none_or(|face| face.screen.shows_inventory)
    }
}

impl Session<'_> {
    /// Shows what a block holds, and gives whether it is one that has something to
    /// show.
    pub(crate) fn open_chest(&mut self, place: Place) -> bool {
        let shared = self.shared;
        let (catalog, numbers) = (&shared.catalog, &shared.catalog.numbers);
        let chests = shared.chests_at(place);
        let [first, ..] = &chests[..] else {
            return false;
        };
        if chests.iter().any(|chest| chest.is_sealed()) {
            let why = "Only Minecraft's own server can open this one";
            self.player.outbox.send(show::above_hand(why, numbers));
            return true;
        }
        let (screen, title) = match &first.holder.kind {
            Kind::Machine(_) => return self.open_machine(first),
            Kind::Plain { .. } if chests.len() > 1 => ("generic_9x6", "container.chestDouble"),
            Kind::Plain { screen, title, .. } => (*screen, *title),
        };
        let Some(screen) = catalog.known("menu", screen) else {
            return false;
        };
        let name = chests.iter().find_map(|chest| chest.name());
        self.open_screen(chests, None, |window| {
            show::screen(window, screen, title, name.as_ref(), numbers)
        });
        true
    }

    /// Opens a screen, in the place of one that is open. `shown` is the packet for
    /// its number.
    pub(crate) fn open_screen(
        &mut self,
        chests: Vec<Arc<Chest>>,
        face: Option<Face>,
        shown: impl FnOnce(i32) -> Frames,
    ) {
        const WINDOWS: i32 = 100;
        self.close_chest();
        // The player's own is always number zero.
        self.windows = self.windows % WINDOWS + 1;
        self.player.outbox.send(shown(self.windows));
        self.shared.move_lid(&chests, true);
        let mut open = Open {
            window: self.windows,
            chests,
            face,
            state: 0,
            drag: Drag::default(),
            slots: Vec::new(),
            carried: None,
        };
        if let Some(now) = self.look_into(&open) {
            self.show_all(&mut open, now);
        }
        self.show_face(&mut open);
        self.open = Some(open);
    }

    /// What is in the screen now, or nothing if its block is gone.
    fn look_into(&self, open: &Open) -> Option<Menu> {
        let (uuid, catalog) = (self.player.uuid, &self.shared.catalog);
        let shows_carried = open.shows_carried();
        let look = |slots: &mut Vec<_>| menu(slots.clone(), &self.player.items(), shows_carried);
        with_slots(&open.chests, Some(uuid), catalog, look).map(|(menu, _)| menu)
    }

    /// Tells the game of all that is in the screen, whatever it has there.
    fn show_all(&self, open: &mut Open, now: Menu) {
        let numbers = &self.shared.catalog.numbers;
        let light = |stack: &Option<Stack>| stack.clone().filter(|it| it.size() < HEAVY);
        open.slots = now.slots.iter().map(light).collect();
        open.carried = light(&now.carried);
        open.state = (open.state + 1) & 0x7fff;
        let told = [open.window, open.state];
        let content = show::content(told, &open.slots, open.carried.as_ref(), numbers);
        self.player.outbox.send(content);
        self.show_news(open, now, &HashMap::new(), None);
    }

    /// Tells the game of what is not as it has it. `claims` are the slots that it
    /// has just changed by itself, and `on_mouse` is what it has there.
    fn show_news(
        &self,
        open: &mut Open,
        now: Menu,
        claims: &HashMap<usize, Claim>,
        on_mouse: Option<Claim>,
    ) {
        let numbers = &self.shared.catalog.numbers;
        for (slot, stack) in now.slots.iter().enumerate() {
            let is_known = match claims.get(&slot) {
                Some(claim) => is_true(*claim, stack.as_ref()),
                None => open.slots.get(slot) == Some(stack),
            };
            if !is_known && let Ok(slot) = i16::try_from(slot) {
                open.state = (open.state + 1) & 0x7fff;
                let told = [open.window, open.state];
                let news = show::slot(told, slot, stack.as_ref(), numbers);
                self.player.outbox.send(news);
            }
        }
        let is_known = match on_mouse {
            Some(claim) => is_true(claim, now.carried.as_ref()),
            None => open.carried == now.carried,
        };
        if !is_known {
            let news = show::on_mouse(now.carried.as_ref(), numbers);
            self.player.outbox.send(news);
        }
        (open.slots, open.carried) = (now.slots, now.carried);
    }

    /// Does what a click in a screen does.
    pub(crate) fn click(&mut self, packet: &mut Take<'_>) -> Result<(), Malformed> {
        let (window, state) = (packet.var()?, packet.var()?);
        let click = Click {
            slot: packet.short()?,
            button: packet.byte()?,
            kind: packet.var()?,
        };
        let mut claims = HashMap::new();
        for _ in 0..count(packet, MOST_CLAIMS)? {
            let slot = usize::try_from(packet.short()?);
            let claim = claim(packet)?;
            if let Ok(slot) = slot {
                claims.insert(slot, claim);
            }
        }
        let on_mouse = claim(packet)?;
        // One that was closed meanwhile.
        let Some(mut open) = self.open.take_if(|open| open.window == window) else {
            return Ok(());
        };
        let (shared, player) = (self.shared, Arc::clone(&self.player));
        let (catalog, numbers) = (&shared.catalog, &shared.catalog.numbers);
        let shows_carried = open.shows_carried();
        let Open { chests, drag, .. } = &mut open;
        let first = chests.first().map(|chest| Arc::clone(&chest.holder));
        let machine = first.as_ref().and_then(|holder| holder.as_machine());
        let may_place = machine.map(|machine| {
            move |slot: usize, stack: &Stack| machine.may_place(slot, stack, catalog)
        });
        let rules = Rules {
            most: &|item| catalog.stack(item),
            may_place: may_place.as_ref().map(|may_place| may_place as _),
        };
        let clicked = with_slots(chests, Some(player.uuid), catalog, |slots| {
            player.with_items(numbers, |items| {
                let mut menu = menu(std::mem::take(slots), items, shows_carried);
                let own = menu.own;
                let thrown = menu.click(click, drag, rules);
                slots.extend_from_slice(&menu.slots[..own]);
                for (slot, stack) in carried_slots().zip(&menu.slots[own..]) {
                    items.note(slot, stack.clone());
                }
                if items.get(OTHER_HAND) != menu.other_hand.as_ref() {
                    items.set(OTHER_HAND, menu.other_hand.clone());
                }
                items.carried.clone_from(&menu.carried);
                (menu, thrown)
            })
        });
        let Some(((now, thrown), has_changed)) = clicked else {
            // The block is gone, which the next tick finds out.
            self.open = Some(open);
            return Ok(());
        };
        if has_changed {
            for chest in &open.chests {
                shared.note_filled(chest);
            }
        }
        if state == open.state {
            self.show_news(&mut open, now, &claims, Some(on_mouse));
        } else {
            // It clicked before it heard of the last change.
            self.show_all(&mut open, now);
        }
        self.open = Some(open);
        self.throw(thrown);
        Ok(())
    }

    /// Tells the game of what others do in the screen, and closes it when its
    /// block is gone or too far away.
    pub(crate) fn watch_chest(&mut self) {
        let Some(mut open) = self.open.take() else {
            return;
        };
        let spot = self.player.spot();
        let is_near = |chest: &Arc<Chest>| spot.distance(chest.place) <= REACH + FURTHER;
        let now = self.look_into(&open);
        let now = now.filter(|_| open.chests.is_empty() || open.chests.iter().any(is_near));
        let is_over = now.is_none();
        if let Some(now) = now {
            self.show_news(&mut open, now, &HashMap::new(), None);
            self.show_face(&mut open);
        }
        let window = open.window;
        self.open = Some(open);
        if is_over {
            let numbers = &self.shared.catalog.numbers;
            self.player.outbox.send(show::close_screen(window, numbers));
            self.close_chest();
        }
    }

    /// The player looks into nothing any more.
    pub(crate) fn close_chest(&mut self) {
        let Some(open) = self.open.take() else {
            return;
        };
        self.shared.move_lid(&open.chests, false);
        let catalog = &self.shared.catalog;
        let put_away = |items: &mut Items| items.put_away(|item| catalog.stack(item));
        let left = self.player.with_items(&catalog.numbers, put_away);
        self.throw(left);
    }
}
