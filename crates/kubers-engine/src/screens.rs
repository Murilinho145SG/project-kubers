//! The screens of mods. A player's game has them from the mod's file, and is told
//! what their bars and texts say.

use std::collections::BTreeMap;
use std::sync::Arc;

use kubers_core::KrsScreen;

use crate::bytes::{Malformed, Place, Put, Take};
use crate::catalog::SCREEN;
use crate::chests::Open;
use crate::holder::Chest;
use crate::machine::{Machine, Works};
use crate::mods::Event;
use crate::session::Session;
use crate::show;

/// As many letters as a game takes in one text, with some to spare.
const LONGEST: usize = 8000;

/// A screen that a mod wants somebody to see.
#[derive(Debug)]
pub(crate) enum Wanted {
    /// That of a block.
    Block(Place),
    /// One that belongs to none, with what its texts say.
    Own {
        /// The id of the mod.
        by: String,
        screen: KrsScreen,
        texts: BTreeMap<String, String>,
    },
}

/// What a screen of a mod shows besides slots, as the player's game has it.
#[derive(Debug)]
pub(crate) struct Face {
    /// What mods know it by.
    name: String,
    pub(crate) screen: KrsScreen,
    numbers: Vec<i32>,
    /// Nothing for what a text says by itself.
    texts: Vec<Option<String>>,
}

/// A game is told numbers in 16 bits.
fn halves(number: i32) -> [i32; 2] {
    [number & 0xffff, number >> 16 & 0xffff]
}

/// The numbers that a game is told of, in the order of `KrsMenu` in `kubers-krs`.
fn numbers(screen: &KrsScreen, machine: &Machine, works: &Works) -> Vec<i32> {
    let bars = screen.bars.iter();
    let bars = bars.map(|bar| works.bars.get(bar).copied().unwrap_or(0) & 0xffff);
    let mut numbers: Vec<_> = bars.collect();
    numbers.extend(halves(works.energy));
    for tank in works.tanks.iter().take(machine.about.tanks.len()) {
        numbers.push(tank.fluid);
        numbers.extend(halves(tank.amount));
    }
    numbers
}

fn cut(text: &str) -> String {
    text.chars().take(LONGEST).collect()
}

fn texts(screen: &KrsScreen, all: &BTreeMap<String, String>) -> Vec<Option<String>> {
    let texts = screen.texts.iter();
    texts.map(|id| all.get(id).map(|text| cut(text))).collect()
}

fn put_text(packet: &mut Vec<u8>, text: Option<&String>) {
    packet.count(text.iter().count());
    if let Some(text) = text {
        packet.string(text);
    }
}

impl Session<'_> {
    /// Opens the screen of a mod's block, and gives whether it has one.
    pub(crate) fn open_machine(&mut self, chest: &Arc<Chest>) -> bool {
        let Some(machine) = chest.holder.as_machine() else {
            return false;
        };
        let Some(screen) = machine.about.screen.clone() else {
            return false;
        };
        let texts = chest.with_works(|works| texts(&screen, &works.texts));
        let title = format!("block.{}.{}", machine.by, machine.id);
        let texts = texts.unwrap_or_default();
        self.open_face(vec![Arc::clone(chest)], &machine.by, screen, texts, &title)
    }

    fn open_face(
        &mut self,
        chests: Vec<Arc<Chest>>,
        by: &str,
        screen: KrsScreen,
        texts: Vec<Option<String>>,
        title: &str,
    ) -> bool {
        let catalog = &self.shared.catalog;
        let Some(kind) = catalog.known("menu", SCREEN) else {
            return false;
        };
        let mut opening = Vec::new();
        opening.string(by);
        opening.string(&screen.id);
        opening.count(texts.len());
        for text in &texts {
            put_text(&mut opening, text.as_ref());
        }
        let face = Face {
            name: format!("{by}:{}", screen.id),
            screen,
            numbers: Vec::new(),
            texts,
        };
        self.open_screen(chests, Some(face), |window| {
            show::screen_of_mod([window, kind], title, &opening, &catalog.numbers)
        });
        true
    }

    /// Opens what a mod wants the player to see, if there is anything.
    pub(crate) fn open_wanted(&mut self) {
        match self.player.take_wanted() {
            Some(Wanted::Block(place)) => {
                self.open_chest(place);
            }
            Some(Wanted::Own {
                by,
                screen,
                texts: all,
            }) => {
                let title = format!("screen.{by}.{}", screen.id);
                let texts = texts(&screen, &all);
                self.open_face(Vec::new(), &by, screen, texts, &title);
            }
            None => {}
        }
    }

    /// Tells the game of what the screen shows and it does not know yet.
    pub(crate) fn show_face(&self, open: &mut Open) {
        // One that belongs to no block stays as it is.
        let ([chest], Some(face)) = (&open.chests[..], &mut open.face) else {
            return;
        };
        let Some(machine) = chest.holder.as_machine() else {
            return;
        };
        let now = chest.with_works(|works| {
            let numbers = numbers(&face.screen, machine, works);
            (numbers, texts(&face.screen, &works.texts))
        });
        let Some((now, texts)) = now else {
            return;
        };
        let (outbox, packets) = (&self.player.outbox, &self.shared.catalog.numbers);
        // All of them are zero when it opens.
        face.numbers.resize(now.len(), 0);
        for (index, (new, old)) in (0..).zip(now.iter().zip(&face.numbers)) {
            if new != old {
                outbox.send(show::number([open.window, index, *new], packets));
            }
        }
        for (index, (new, old)) in (0..).zip(texts.iter().zip(&face.texts)) {
            if new != old {
                let mut text = Vec::new();
                text.var(open.window);
                text.var(index);
                put_text(&mut text, new.as_ref());
                outbox.send(show::payload("kubers_krs:new_text", &text, packets));
            }
        }
        (face.numbers, face.texts) = (now, texts);
    }

    /// Tells a mod that a button on its screen was pressed.
    pub(crate) async fn press(&mut self, packet: &mut Take<'_>) -> Result<(), Malformed> {
        let (window, button) = (packet.var()?, packet.var()?);
        let mods = &self.shared.mods;
        if let Some(open) = self.open.as_ref().filter(|open| open.window == window)
            && let Some(face) = &open.face
            && let Ok(button) = usize::try_from(button)
            && let Some(button) = face.screen.buttons.get(button)
            && let Some(whom) = mods.owner(&face.name)
        {
            let place = open.chests.first().map(|chest| chest.place);
            let event = Event::button_pressed(&face.name, button, &self.player, place);
            mods.tell(whom, event, &self.player).await;
        }
        Ok(())
    }
}
