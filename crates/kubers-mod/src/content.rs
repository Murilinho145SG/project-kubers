//! The kinds of things that a mod adds, as `#[block]` and the others make them out
//! of structs.

use std::marker::PhantomData;

use crate::event::{
    Broken, Changed, Died, Eaten, Hit, ItemUsed, Mined, MobHurt, MobUsed, Placed, Pressed, Stepped,
    Think, Tick, Updated, Used, report,
};
use crate::state::{Here, Key};
use crate::{
    Action, BlockEvents, BlockSettings, FluidSettings, ItemEvents, ItemSettings, Mob, MobEvents,
    MobSettings, Place, Player, Result, ScreenEvents, ScreenSettings, host, part,
};

#[doc(hidden)]
pub use crate::part::Part;
#[doc(hidden)]
pub use crate::state::Data;

/// A kind of block, which [`#[block]`](macro@crate::block) makes.
pub trait BlockType: Sized + 'static {
    /// Its whole name.
    const ID: &'static str;
    #[doc(hidden)]
    const HAS_DATA: bool;

    #[doc(hidden)]
    fn describe(it: BlockSettings) -> BlockSettings;
    #[doc(hidden)]
    fn make(place: Place, data: &Data) -> Self;
    #[doc(hidden)]
    fn keep(&self, data: &mut Data);
    #[doc(hidden)]
    fn handler() -> Option<BlockHandler>;

    /// The block somewhere, with all that it holds and remembers, or `None` when
    /// it is another one. What is changed is kept when it goes.
    ///
    /// Do not ask a block for itself while it does something: that would be two
    /// of the same, and what the first one remembers counts.
    #[must_use]
    fn at(place: Place) -> Option<Here<Self>> {
        let is_there = place.block().is_some_and(|block| block.id() == Self::ID);
        is_there.then(|| open_block(place))
    }
}

fn open_block<T: BlockType>(place: Place) -> Here<T> {
    let key = Key::Block {
        block: T::ID,
        place,
    };
    let data = if T::HAS_DATA {
        key.read()
    } else {
        Data::default()
    };
    Here::new(key, T::make(place, &data), T::keep)
}

/// A kind of item, which [`#[item]`](macro@crate::item) makes.
pub trait ItemType: Sized + 'static {
    /// Its whole name.
    const ID: &'static str;

    #[doc(hidden)]
    fn describe(it: ItemSettings) -> ItemSettings;
    #[doc(hidden)]
    fn make() -> Self;
    #[doc(hidden)]
    fn handler() -> Option<ItemHandler>;
}

/// A kind of creature, which [`#[mob]`](macro@crate::mob) makes.
pub trait MobType: Sized + 'static {
    /// Its whole name.
    const ID: &'static str;
    #[doc(hidden)]
    const HAS_DATA: bool;

    #[doc(hidden)]
    fn describe(it: MobSettings) -> MobSettings;
    #[doc(hidden)]
    fn make(data: &Data) -> Self;
    #[doc(hidden)]
    fn keep(&self, data: &mut Data);
    #[doc(hidden)]
    fn handler() -> Option<MobHandler>;

    /// What a creature remembers, or `None` when it is of another kind. What is
    /// changed is kept when it goes. As with [`BlockType::at`], not for one that is
    /// doing something.
    #[must_use]
    fn of(mob: &Mob) -> Option<Here<Self>> {
        (mob.kind().id() == Self::ID).then(|| open_mob(mob))
    }
}

fn open_mob<T: MobType>(mob: &Mob) -> Here<T> {
    let key = Key::Mob(mob.clone());
    let data = if T::HAS_DATA {
        key.read()
    } else {
        Data::default()
    };
    Here::new(key, T::make(&data), T::keep)
}

/// A kind of fluid, which [`#[fluid]`](macro@crate::fluid) makes.
pub trait FluidType: Sized + 'static {
    /// Its whole name.
    const ID: &'static str;

    #[doc(hidden)]
    fn describe(it: FluidSettings) -> FluidSettings;
}

/// A screen that belongs to no block, which [`#[screen]`](macro@crate::screen)
/// makes.
pub trait ScreenType: Sized + 'static {
    /// Its name.
    const ID: &'static str;

    #[doc(hidden)]
    fn describe(it: ScreenSettings) -> ScreenSettings;
    #[doc(hidden)]
    fn make() -> Self;
    #[doc(hidden)]
    fn keep(&self);
    #[doc(hidden)]
    fn handler() -> Option<ScreenHandler>;

    /// Shows it to a player, after something was written on its labels. To have it
    /// say something else, open it again.
    ///
    /// # Errors
    ///
    /// Fails when the mod does not add it, or they have left.
    fn open(player: &Player, write: impl FnOnce(&Self)) -> Result {
        let texts = part::written(|| write(&Self::make()));
        host::open_screen(player.id, Self::ID, &texts)
    }
}

/// What happened to a block.
pub(crate) enum BlockEvent {
    Used(Used),
    Placed(Placed),
    Broken(Broken),
    Tick(Tick),
    Changed(Changed),
    Pressed(Place, Pressed),
    Updated(Updated),
    Stepped(Stepped),
}

impl BlockEvent {
    pub(crate) fn place(&self) -> Place {
        match self {
            Self::Used(e) => e.place,
            Self::Placed(e) => e.place,
            Self::Broken(e) => e.place,
            Self::Tick(e) => e.place,
            Self::Changed(e) => e.place,
            Self::Pressed(place, _) => *place,
            Self::Updated(e) => e.place,
            Self::Stepped(e) => e.place,
        }
    }
}

/// What happened to an item.
pub(crate) enum ItemEvent {
    Used(ItemUsed),
    Eaten(Eaten),
    Hit(Hit),
    Mined(Mined),
}

/// What happened to a creature.
pub(crate) enum MobEvent {
    Used(MobUsed),
    Hurt(MobHurt),
    Died(Died),
    Think(Think),
}

impl MobEvent {
    fn mob(&self) -> &Mob {
        match self {
            Self::Used(e) => &e.mob,
            Self::Hurt(e) => &e.mob,
            Self::Died(e) => &e.mob,
            Self::Think(e) => &e.mob,
        }
    }
}

macro_rules! handlers {
    ($($handler:ident($event:ty) $kind:ident $events:ident $tell:ident;)*) => {$(
        /// Tells a kind of thing what happened, and gives whether it did anything.
        #[doc(hidden)]
        #[derive(Clone, Copy)]
        #[expect(missing_debug_implementations, reason = "it is just a function")]
        pub struct $handler(pub(crate) fn($event) -> bool);

        impl<T: $kind + $events> HasEvents for &Probe<T, $handler> {
            type Handler = $handler;

            fn handler(&self) -> Option<$handler> {
                Some($handler($tell::<T>))
            }
        }
    )*};
}

handlers! {
    BlockHandler(BlockEvent) BlockType BlockEvents tell_block;
    ItemHandler(ItemEvent) ItemType ItemEvents tell_item;
    MobHandler(MobEvent) MobType MobEvents tell_mob;
    ScreenHandler(&Pressed) ScreenType ScreenEvents tell_screen;
}

fn tell_block<T: BlockType + BlockEvents>(event: BlockEvent) -> bool {
    let mut block = open_block::<T>(event.place());
    let result = match event {
        BlockEvent::Used(e) => {
            return match block.used(&e) {
                Action::Done => true,
                Action::OpenScreen => {
                    report(e.player.open_block(e.place));
                    true
                }
                // The game shows its screen by itself.
                Action::Pass => false,
            };
        }
        BlockEvent::Placed(e) => block.placed(&e),
        BlockEvent::Broken(e) => block.broken(&e),
        BlockEvent::Tick(e) => block.tick(&e),
        BlockEvent::Changed(e) => block.changed(&e),
        BlockEvent::Pressed(_, e) => block.pressed(&e),
        BlockEvent::Updated(e) => block.updated(&e),
        BlockEvent::Stepped(e) => block.stepped(&e),
    };
    report(result);
    true
}

fn tell_item<T: ItemType + ItemEvents>(event: ItemEvent) -> bool {
    let mut item = T::make();
    let result = match event {
        ItemEvent::Used(e) => return item.used(&e) != Action::Pass,
        ItemEvent::Eaten(e) => item.eaten(&e),
        ItemEvent::Hit(e) => item.hit(&e),
        ItemEvent::Mined(e) => item.mined(&e),
    };
    report(result);
    true
}

fn tell_mob<T: MobType + MobEvents>(event: MobEvent) -> bool {
    let mut mob = open_mob::<T>(event.mob());
    let result = match event {
        MobEvent::Used(e) => return mob.used(&e) != Action::Pass,
        MobEvent::Hurt(e) => mob.hurt(&e),
        MobEvent::Died(e) => mob.died(&e),
        MobEvent::Think(e) => mob.think(&e),
    };
    report(result);
    true
}

fn tell_screen<T: ScreenType + ScreenEvents>(event: &Pressed) -> bool {
    report(T::make().pressed(event));
    true
}

/// Finds out whether a type has the trait for its events: the compiler takes
/// [`HasEvents`] when it has, and [`HasNone`] when not.
#[doc(hidden)]
#[derive(Debug)]
pub struct Probe<T, H>(PhantomData<fn() -> (T, H)>);

#[expect(clippy::new_without_default, reason = "only macros make one")]
impl<T, H> Probe<T, H> {
    #[must_use]
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

#[doc(hidden)]
pub trait HasEvents {
    type Handler;
    fn handler(&self) -> Option<Self::Handler>;
}

#[doc(hidden)]
pub trait HasNone {
    type Handler;
    fn handler(&self) -> Option<Self::Handler>;
}

impl<T, H> HasNone for Probe<T, H> {
    type Handler = H;

    fn handler(&self) -> Option<H> {
        None
    }
}
