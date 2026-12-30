//! What games are told of a creature besides where it is.

use crate::bytes::Put;
use crate::frame::packet;
use crate::nbt::Tag;
use crate::numbers::Numbers;

/// What there is to see of it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Traits {
    pub(super) health: f32,
    /// Whether it is a child. Monsters never are, and games would not know what is
    /// meant.
    pub(super) is_child: Option<bool>,
    pub(super) name: Option<Tag>,
    /// What effects do to how it looks.
    pub(super) flags: u8,
}

/// What everybody gets to see at once of what happens to a creature.
#[derive(Debug, Clone, Copy)]
pub(super) enum Sign {
    /// Falls over, with its last sound.
    Dies = 3,
    Hearts = 18,
    /// Goes up in smoke.
    Vanishes = 60,
}

impl Traits {
    /// Where a game keeps each of them, and in which form.
    pub(crate) fn packet(&self, id: i32, numbers: &Numbers) -> Vec<u8> {
        const FLAGS: (u8, i32) = (0, 0);
        const NAME: (u8, i32) = (2, 6);
        const HEALTH: (u8, i32) = (9, 3);
        const IS_CHILD: (u8, i32) = (16, 8);
        const NO_MORE: u8 = 0xff;
        let mut packet = packet(numbers.play_to.set_entity_data);
        packet.var(id);
        let begin = |packet: &mut Vec<u8>, (place, form): (u8, i32)| {
            packet.byte(place);
            packet.var(form);
        };
        begin(&mut packet, FLAGS);
        packet.byte(self.flags);
        begin(&mut packet, NAME);
        packet.flag(self.name.is_some());
        if let Some(name) = &self.name {
            name.put(&mut packet);
        }
        begin(&mut packet, HEALTH);
        packet.float(self.health);
        if let Some(is_child) = self.is_child {
            begin(&mut packet, IS_CHILD);
            packet.flag(is_child);
        }
        packet.byte(NO_MORE);
        packet
    }
}

pub(super) fn event(id: i32, event: u8, numbers: &Numbers) -> Vec<u8> {
    let mut packet = packet(numbers.play_to.entity_event);
    packet.int(id);
    packet.byte(event);
    packet
}

/// Has it turn red and cry out. `cause` is a number of the kinds of damage.
pub(super) fn hurt(id: i32, cause: i32, numbers: &Numbers) -> Vec<u8> {
    let mut packet = packet(numbers.play_to.damage_event);
    packet.var(id);
    packet.var(cause);
    // Neither by whom nor from where, which only matters for players.
    packet.var(0);
    packet.var(0);
    packet.flag(false);
    packet
}
