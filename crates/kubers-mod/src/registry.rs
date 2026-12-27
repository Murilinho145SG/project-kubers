//! Where a mod says what it adds: what its `start` function gets.

mod change;
mod recipe;

use std::any::{Any, TypeId};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::rc::Rc;

use serde_json::{Value as Json, json};

use crate::content::{BlockHandler, ItemHandler, MobHandler, ScreenHandler};
use crate::settings::{About, OWN_MATERIAL};
use crate::watch::{Command, Event, Reply};
use crate::{
    Block, BlockSettings, BlockType, FluidSettings, FluidType, HookCall, Item, ItemSettings,
    ItemType, MobSettings, MobType, ModSettings, ScreenSettings, ScreenType,
};

pub use change::{BlockChange, Changeable, ItemChange, MobChange};
pub use recipe::Recipe;

/// A block of the mod, as far as telling it things goes.
#[derive(Default)]
pub(crate) struct KnownBlock {
    pub(crate) handler: Option<BlockHandler>,
    /// How often its `tick` is called, if by itself.
    pub(crate) ticks: Option<u32>,
    pub(crate) buttons: Vec<&'static str>,
}

/// A screen of the mod that belongs to no block.
pub(crate) struct KnownScreen {
    pub(crate) handler: Option<ScreenHandler>,
    pub(crate) buttons: Vec<&'static str>,
}

/// All that is to be told of what happens.
#[derive(Default)]
pub(crate) struct Handlers {
    pub(crate) blocks: BTreeMap<&'static str, KnownBlock>,
    pub(crate) items: BTreeMap<&'static str, ItemHandler>,
    pub(crate) mobs: BTreeMap<&'static str, MobHandler>,
    pub(crate) screens: BTreeMap<&'static str, KnownScreen>,
    pub(crate) commands: BTreeMap<String, Run>,
    pub(crate) hooks: BTreeMap<String, Ask>,
    /// By the type of the event. Each is a [`Watcher`].
    watchers: BTreeMap<TypeId, Vec<Box<dyn Any>>>,
}

type Run = Rc<dyn Fn(&mut Command)>;
type Ask = Rc<dyn Fn(&mut HookCall)>;
type Watcher<E> = Box<dyn Fn(&mut E)>;

impl Handlers {
    /// Tells all that want to know of an event, one after the other.
    pub(crate) fn raise<E: Event>(&self, event: &mut E) {
        let watchers = self.watchers.get(&TypeId::of::<E>());
        for watcher in watchers.into_iter().flatten() {
            if let Some(watcher) = watcher.downcast_ref::<Watcher<E>>() {
                watcher(event);
            }
        }
    }
}

/// What a mod adds to the game, and what it wants to know of. The function with
/// [`#[kubers_mod::main]`](macro@crate::main) gets it, to say all of it once.
///
/// That function is called before there is a world: it says what there is, and does
/// nothing else.
#[derive(Default)]
pub struct Registry {
    pub(crate) handlers: Handlers,
    pub(crate) about: About,
    asks: BTreeSet<&'static str>,
    recipes: Vec<Json>,
    without_recipes: Vec<String>,
}

impl fmt::Debug for Registry {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.about.0.fmt(formatter)
    }
}

/// What something is called without the mod's id before it.
fn own_name(id: &str) -> &str {
    id.split_once(':').map_or(id, |(_, name)| name)
}

/// `big_lamp` is Big Lamp, for those that have no other name.
fn title(id: &str) -> String {
    let words = id.split('_').filter(|word| !word.is_empty()).map(|word| {
        let (first, rest) = word.split_at(1);
        first.to_uppercase() + rest
    });
    words.collect::<Vec<_>>().join(" ")
}

impl Registry {
    fn add(&mut self, part: &str, id: &str, mut about: About) {
        if part != "screens" && !about.has("name") {
            about.set("name", title(own_name(id)));
        }
        self.about.add(part, id, about);
    }

    /// Adds a block, with the item that places it.
    pub fn block<T: BlockType>(&mut self) -> Added<'_> {
        let (mut about, buttons) = T::describe(BlockSettings::default()).finish();
        // Only the mod itself has to do with it.
        let ticks = about.0.remove("ticks").and_then(|ticks| ticks.as_u64());
        let known = KnownBlock {
            handler: T::handler(),
            ticks: ticks.and_then(|ticks| ticks.try_into().ok()),
            buttons,
        };
        self.handlers.blocks.insert(T::ID, known);
        self.add("blocks", T::ID, about);
        self.added(Block::named(T::ID).item())
    }

    /// Adds an item.
    pub fn item<T: ItemType>(&mut self) -> Added<'_> {
        let mut about = T::describe(ItemSettings::default()).about;
        if let Some(Json::Object(mut material)) = about.0.remove(OWN_MATERIAL)
            && let Some(Json::String(id)) = material.remove("id")
        {
            self.about.add("materials", &id, About(material));
        }
        if let Some(handler) = T::handler() {
            // These do something of their own when they are used.
            if !["food", "tool", "armor"].iter().any(|own| about.has(own)) {
                about.set("usable", true);
            }
            self.handlers.items.insert(T::ID, handler);
        }
        self.add("items", T::ID, about);
        self.added(Item::named(T::ID))
    }

    /// Adds a creature, with the item that brings one: what is made with
    /// [`recipe`](Added::recipe) here is that item.
    pub fn mob<T: MobType>(&mut self) -> Added<'_> {
        let mut about = T::describe(MobSettings::default()).about;
        if let Some(handler) = T::handler() {
            about.set("thinks", true);
            self.handlers.mobs.insert(T::ID, handler);
        }
        self.add("mobs", T::ID, about);
        self.added(crate::MobKind::named(T::ID).egg())
    }

    /// Adds a fluid, with its bucket: what is made with [`recipe`](Added::recipe)
    /// here is the bucket.
    pub fn fluid<T: FluidType>(&mut self) -> Added<'_> {
        self.add("fluids", T::ID, T::describe(FluidSettings::default()).about);
        self.added(format!("{}_bucket", T::ID).into())
    }

    /// Adds a screen that belongs to no block. The mod shows it with
    /// [`ScreenType::open`].
    pub fn screen<T: ScreenType>(&mut self) {
        let settings = T::describe(ScreenSettings::default());
        let known = KnownScreen {
            handler: T::handler(),
            buttons: settings.buttons,
        };
        self.handlers.screens.insert(T::ID, known);
        self.add("screens", T::ID, settings.about);
    }

    fn added(&mut self, item: Item) -> Added<'_> {
        Added {
            registry: self,
            item,
        }
    }

    /// Adds a way to make an item that is there without this mod.
    pub fn recipe(&mut self, makes: impl Into<Item>, recipe: Recipe) {
        self.recipes.push(recipe.making(&makes.into()));
    }

    /// Has one of the recipes of the game or of other mods be gone, by its whole
    /// name, such as `minecraft:tnt`.
    pub fn remove_recipe(&mut self, name: &str) {
        self.without_recipes.push(name.to_owned());
    }

    /// Has a function be told whenever something happens anywhere in the game.
    /// What it is about is up to the type that the function takes:
    ///
    /// ```
    /// use kubers_mod::prelude::*;
    ///
    /// fn soft_landing(e: &mut Hurt) {
    ///     if e.cause == Cause::Fall {
    ///         e.cancel();
    ///     }
    /// }
    ///
    /// fn start(game: &mut Registry) {
    ///     game.on(soft_landing);
    ///     game.on(|e: &mut Joined| e.player.say("Welcome!"));
    /// }
    /// ```
    ///
    /// Those that there are: [`Breaking`](crate::Breaking),
    /// [`Placing`](crate::Placing), [`Using`](crate::Using),
    /// [`Spawning`](crate::Spawning), [`Hurt`](crate::Hurt), [`Chat`](crate::Chat),
    /// [`Joined`](crate::Joined), [`Killed`](crate::Killed) and
    /// [`EverySecond`](crate::EverySecond).
    pub fn on<E: Event, R: Reply>(&mut self, tell: impl Fn(&mut E) -> R + 'static) {
        self.asks.extend(E::ASKS);
        let watcher: Watcher<E> = Box::new(move |event| tell(event).reply(None));
        let watchers = self.handlers.watchers.entry(TypeId::of::<E>());
        watchers.or_default().push(Box::new(watcher));
    }

    /// Adds a command, which players write after a slash. What the function gives
    /// is said to who used it: a text, or a `Result` with one, whose `Err` is red.
    pub fn command<R: Reply>(
        &mut self,
        name: &str,
        run: impl Fn(&mut Command) -> R + 'static,
    ) -> AddedCommand<'_> {
        let run = Rc::new(move |e: &mut Command| {
            let answer = run(e);
            answer.reply(Some(&e.player));
        });
        self.handlers.commands.insert(name.to_owned(), run);
        self.about.add("commands", name, About::default());
        AddedCommand {
            registry: self,
            name: name.to_owned(),
        }
    }

    /// Has a function be asked whenever a method of the game is called, or one of
    /// any mod that is written in Java. For all that there is no better way for:
    /// methods can be other ones in the next version of the game.
    ///
    /// The class is named with its package, and with a `$` before one that is
    /// within another.
    pub fn hook(
        &mut self,
        class: &str,
        method: &str,
        ask: impl Fn(&mut HookCall) + 'static,
    ) -> AddedHook<'_> {
        let mut about = About::default();
        about.set("class", class);
        about.set("method", method);
        AddedHook {
            registry: self,
            about,
            ask: Rc::new(ask),
        }
    }

    /// Changes something that is there without this mod, of the game or of other
    /// mods: an item, a block or a creature. What is not said stays as it is.
    ///
    /// ```
    /// use kubers_mod::prelude::*;
    ///
    /// fn start(game: &mut Registry) {
    ///     game.change(items::ENDER_PEARL).stack(64);
    ///     game.change(mobs::ZOMBIE).health(30);
    /// }
    /// ```
    pub fn change<T: Changeable>(&mut self, what: T) -> T::Change<'_> {
        what.change(self)
    }

    /// All of it, the way `kubers build` writes it down.
    pub(crate) fn describe(&self, about: ModSettings) -> Json {
        let mut all = about.about;
        all.0.extend(self.about.0.clone());
        for part in ["blocks", "items", "mobs", "fluids"] {
            if let Some(Json::Object(things)) = all.0.get_mut(part) {
                let things = std::mem::take(things).into_iter();
                let things = things.map(|(id, thing)| (own_name(&id).to_owned(), thing));
                let things: serde_json::Map<_, _> = things.collect();
                all.set(part, things);
            }
        }
        all.set("recipes", &self.recipes);
        all.set("asks", &self.asks);
        if !self.without_recipes.is_empty() {
            let changes = all.0.entry("changes").or_insert_with(|| json!({}));
            changes["without_recipes"] = json!(self.without_recipes);
        }
        Json::Object(all.0)
    }
}

/// Something that was added, which there can be ways to make.
#[derive(Debug)]
pub struct Added<'a> {
    registry: &'a mut Registry,
    item: Item,
}

#[expect(
    clippy::return_self_not_must_use,
    clippy::must_use_candidate,
    reason = "it is all done by then"
)]
impl Added<'_> {
    /// How players make it. There may be several ways.
    pub fn recipe(self, recipe: Recipe) -> Self {
        self.registry.recipe(&self.item, recipe);
        self
    }
}

/// A command that was added.
#[derive(Debug)]
pub struct AddedCommand<'a> {
    registry: &'a mut Registry,
    name: String,
}

impl AddedCommand<'_> {
    /// Has only operators use it.
    pub fn operators_only(self) {
        let mut about = About::default();
        about.set("op", true);
        self.registry.about.add("commands", &self.name, about);
    }
}

/// A hook, which is added when this goes.
pub struct AddedHook<'a> {
    registry: &'a mut Registry,
    about: About,
    ask: Ask,
}

impl fmt::Debug for AddedHook<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.about.0.fmt(formatter)
    }
}

#[expect(
    clippy::return_self_not_must_use,
    clippy::must_use_candidate,
    reason = "it is added when it goes"
)]
impl AddedHook<'_> {
    /// What the method takes, by the short names of the classes, to tell it from
    /// others of the same name.
    pub fn takes(mut self, types: &[&str]) -> Self {
        self.about.set("takes", types);
        self
    }

    /// Asks when the method is done, with what it gives. Otherwise it is before
    /// anything of it is done.
    pub fn at_end(mut self) -> Self {
        self.about.set("at", "end");
        self
    }
}

impl Drop for AddedHook<'_> {
    fn drop(&mut self) {
        // By what it is and not by its number, which would be another hook's when
        // a new version of the mod takes over.
        let about = Json::Object(self.about.0.clone()).to_string();
        let hash = about.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        });
        let hooks = &mut self.registry.handlers.hooks;
        let mut id = format!("hook_{hash:x}");
        while hooks.contains_key(&id) {
            id.push_str("_too");
        }
        hooks.insert(id.clone(), Rc::clone(&self.ask));
        let about = std::mem::take(&mut self.about);
        self.registry.about.add("hooks", &id, about);
    }
}
