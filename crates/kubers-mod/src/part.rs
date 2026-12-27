//! What a block holds and shows, as the fields of its struct.
//!
//! Nothing comes of changing what is not there any more: a block that was broken
//! has no screen to write on.

use std::cell::RefCell;

use crate::{Fluid, Item, Place, Result, WorldError, host};

/// So many of an item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stack {
    /// Which one.
    pub item: Item,
    /// How many.
    pub count: u32,
}

/// So much of a fluid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FluidAmount {
    /// Which one.
    pub fluid: Fluid,
    /// How much, in thousandths of a [`BUCKET`].
    pub amount: u32,
}

/// How much a bucket holds, as fluids are counted.
pub const BUCKET: u32 = 1000;

/// A field that stands for something of a block or a screen. Its name is that of
/// the field.
#[doc(hidden)]
pub trait Part {
    fn part(of: &'static str, name: &'static str, place: Option<Place>) -> Self;
}

macro_rules! parts {
    ($($(#[$about:meta])* $name:ident;)*) => {$(
        $(#[$about])*
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct $name {
            /// The block or screen that it is of.
            pub(crate) of: &'static str,
            pub(crate) name: &'static str,
            /// None when it is of a screen that belongs to no block.
            pub(crate) place: Option<Place>,
        }

        impl Part for $name {
            fn part(of: &'static str, name: &'static str, place: Option<Place>) -> Self {
                Self { of, name, place }
            }
        }
    )*};
}

parts! {
    /// One or more slots for items, with `#[slot(...)]`. The game keeps what is in
    /// them, and drops it when the block goes.
    ///
    /// - `at = (56, 35)`: where the first one is on the screen.
    /// - `size = (3, 2)`: how many there are, across and down. One without it.
    /// - `input`: pipes only put in. `output`: players and pipes only take out.
    ///   `private`: pipes stay out.
    /// - `only = [items::APPLE, tags::COALS]`: what goes in, if not everything.
    ///   That is for players and pipes, not for the mod.
    Slot;
    /// A tank for one fluid at a time, with `#[tank(...)]`. Players fill and empty
    /// it with buckets, and the pipes of any mod with what they carry.
    ///
    /// - `holds = 4 * BUCKET`: how much goes in.
    /// - `at`, `input`, `output`, `private` and `only` are as for a [`Slot`].
    /// - `size = (18, 54)`: how large it is on the screen.
    Tank;
    /// The energy of a block, with `#[energy(...)]`, in the unit that all mods
    /// share. A block has one at most.
    ///
    /// - `holds = 10_000`: how much goes in.
    /// - `takes = 200`: how much cables may bring in a tick, if not as much as fits.
    /// - `gives = 200`: how much it gives to all around it in a tick, by itself.
    Energy;
    /// Something on a screen that fills up, with `#[bar(...)]`.
    ///
    /// - `at = (80, 35)` and `size = (22, 15)`: where it is.
    /// - `fills = Up`: which way, or `Right`. Without it, it is an arrow.
    /// - `color = 0xE8871E`.
    /// - `shows_energy`: does that by itself.
    Bar;
    /// A text on a screen, with `#[label(...)]`.
    ///
    /// - `at = (8, 20)`, `color = 0x1F7A1F`.
    /// - `says = "Ready"`: until the mod writes something else.
    Label;
    /// A button on a screen, with `#[button(...)]`. When a player presses it,
    /// `pressed` is called.
    ///
    /// - `name = "Sell"`, `at = (8, 34)`, `size = (70, 20)`.
    /// - `item = items::BREAD`: drawn on it in place of the name, which players
    ///   see when they point at it.
    Button;
    /// Another way for the block to look, with `#[look(...)]`: a field `lit` of a
    /// block `lamp` has the picture `lamp_lit.png`.
    ///
    /// - `light = 15`: the light that the block gives then, if another.
    Look;
}

impl Slot {
    /// What is in them, one after the other, with `None` for empty ones.
    #[must_use]
    pub fn contents(&self) -> Vec<Option<Stack>> {
        self.place
            .and_then(|place| host::contents(place, self.name))
            .unwrap_or_default()
    }

    /// The first items there are, if any.
    #[must_use]
    pub fn first(&self) -> Option<Stack> {
        self.contents().into_iter().flatten().next()
    }

    /// How many of an item there are.
    #[must_use]
    pub fn count(&self, item: impl Into<Item>) -> u32 {
        let item = item.into();
        let stacks = self.contents().into_iter().flatten();
        let these = stacks.filter(|stack| stack.item == item);
        these.map(|stack| stack.count).sum()
    }

    /// Whether there is one of an item.
    #[must_use]
    pub fn has(&self, item: impl Into<Item>) -> bool {
        self.count(item) > 0
    }

    /// Puts items in: all of them, or none.
    ///
    /// # Errors
    ///
    /// Fails when they do not fit, or there is no such item.
    pub fn add(&self, item: impl Into<Item>, count: u32) -> Result {
        let place = self.place.ok_or(WorldError::NotYours)?;
        host::insert(place, self.name, &item.into(), count)
    }

    /// Takes items out: all of them, or none.
    ///
    /// # Errors
    ///
    /// Fails when there are not as many, or there is no such item.
    pub fn take(&self, item: impl Into<Item>, count: u32) -> Result {
        let place = self.place.ok_or(WorldError::NotYours)?;
        host::extract(place, self.name, &item.into(), count)
    }
}

/// All amounts are in thousandths of a [`BUCKET`].
impl Tank {
    /// What is in it, or `None` when it is empty.
    #[must_use]
    pub fn content(&self) -> Option<FluidAmount> {
        host::fluid(self.place?, self.name)
    }

    /// How much there is of a fluid.
    #[must_use]
    pub fn amount(&self, fluid: impl Into<Fluid>) -> u32 {
        let fluid = fluid.into();
        let there = self.content().filter(|there| there.fluid == fluid);
        there.map_or(0, |there| there.amount)
    }

    /// Puts a fluid in: all of it, or none.
    ///
    /// # Errors
    ///
    /// Fails when it does not fit, another fluid is in there, or there is no such
    /// fluid.
    pub fn add(&self, fluid: impl Into<Fluid>, amount: u32) -> Result {
        let place = self.place.ok_or(WorldError::NotYours)?;
        host::add_fluid(place, self.name, &fluid.into(), amount)
    }

    /// Uses up a fluid: all of it, or none.
    ///
    /// # Errors
    ///
    /// Fails when there is not as much of it, or there is no such fluid.
    pub fn take(&self, fluid: impl Into<Fluid>, amount: u32) -> Result {
        let place = self.place.ok_or(WorldError::NotYours)?;
        host::use_fluid(place, self.name, &fluid.into(), amount)
    }
}

impl Energy {
    /// How much there is.
    #[must_use]
    pub fn amount(&self) -> u32 {
        self.place.and_then(host::energy).unwrap_or(0)
    }

    /// Adds as much as still fits, and tells how much that was.
    pub fn add(&self, amount: u32) -> u32 {
        let added = self.place.map(|place| host::add_energy(place, amount));
        added.and_then(Result::ok).unwrap_or(0)
    }

    /// Uses up energy: all of it, or none.
    ///
    /// # Errors
    ///
    /// Fails when there is not as much.
    pub fn take(&self, amount: u32) -> Result {
        let place = self.place.ok_or(WorldError::NotYours)?;
        host::use_energy(place, amount)
    }
}

impl Bar {
    /// Shows that so much is done of all there is to do.
    pub fn set(&self, done: u32, of: u32) {
        let thousandths = u64::from(done) * 1000 / u64::from(of.max(1));
        let thousandths = u32::try_from(thousandths.min(1000)).unwrap_or(1000);
        if let Some(place) = self.place {
            let _ = host::set_bar(place, self.name, thousandths);
        }
    }
}

thread_local! {
    /// What was written on a screen that is about to be opened.
    static WRITTEN: RefCell<Vec<(&'static str, String)>> = const { RefCell::new(Vec::new()) };
}

impl Label {
    /// Writes something else there.
    pub fn set(&self, text: impl AsRef<str>) {
        let text = text.as_ref();
        match self.place {
            Some(place) => {
                let _ = host::set_text(place, self.name, text);
            }
            None => WRITTEN.with_borrow_mut(|all| all.push((self.name, text.to_owned()))),
        }
    }
}

/// Gives what is written on labels of a screen without a block meanwhile.
pub(crate) fn written(does: impl FnOnce()) -> Vec<(&'static str, String)> {
    WRITTEN.take();
    does();
    WRITTEN.take()
}

/// What the block looks like when nothing else is said.
const PLAIN: &str = "plain";

/// A block stays the same one when it looks another way: it goes on waiting, and
/// keeps its front.
impl Look {
    /// Has the block look like this.
    pub fn show(&self) {
        self.set(self.name);
    }

    /// Has the block look as usual again, if it looks like this.
    pub fn hide(&self) {
        if self.is_shown() {
            self.set(PLAIN);
        }
    }

    /// Shows it or hides it.
    pub fn show_if(&self, is_shown: bool) {
        if is_shown {
            self.show();
        } else {
            self.hide();
        }
    }

    /// Whether the block looks like this.
    #[must_use]
    pub fn is_shown(&self) -> bool {
        self.place.and_then(host::look_at).as_deref() == Some(self.name)
    }

    fn set(&self, look: &str) {
        if let Some(place) = self.place {
            let _ = host::set_look(place, look);
        }
    }
}
