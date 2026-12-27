//! What a mod remembers: what each of its blocks and creatures has in its fields,
//! and what is for the whole mod. All of it is kept with the world, and handed on
//! when a new version of the mod takes over.

use std::any::Any;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json};

use crate::{Mob, Place, host};

/// The fields of a block or a creature, by their names.
#[doc(hidden)]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Data(Map<String, Json>);

impl Data {
    /// What is new since an older version of the mod gets its default, and so does
    /// what is now of another type.
    #[must_use]
    pub fn get<T: DeserializeOwned + Default>(&self, field: &str) -> T {
        let Some(kept) = self.0.get(field) else {
            return T::default();
        };
        T::deserialize(kept).unwrap_or_else(|error| {
            host::log(&format!("what was kept as \"{field}\" is lost: {error}"));
            T::default()
        })
    }

    /// # Panics
    ///
    /// Panics when the value cannot be written as JSON.
    pub fn set<T: Serialize>(&mut self, field: &str, value: &T) {
        let value = serde_json::to_value(value)
            .unwrap_or_else(|error| panic!("\"{field}\" cannot be remembered: {error}"));
        self.0.insert(field.to_owned(), value);
    }
}

/// A block's fields, with which kind of block it was that had them.
#[derive(Serialize, Deserialize)]
struct OfBlock {
    block: String,
    data: Data,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    /// By the world that they are in.
    blocks: BTreeMap<String, BTreeMap<Place, OfBlock>>,
    mobs: BTreeMap<Mob, Data>,
    /// What is for the whole mod, as long as it was not asked for.
    saved: BTreeMap<String, Json>,
}

/// A value for the whole mod that is in memory.
trait Remembered: Any {
    fn write(&self) -> Json;
    fn into_any(self: Box<Self>) -> Box<dyn Any>;
}

impl<T: Serialize + 'static> Remembered for T {
    fn write(&self) -> Json {
        serde_json::to_value(self)
            .unwrap_or_else(|error| panic!("this cannot be remembered: {error}"))
    }

    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
}

thread_local! {
    static KEPT: RefCell<Kept> = RefCell::default();
    /// Those that were asked for, and None for those that are in use.
    static OPEN: RefCell<BTreeMap<&'static str, Option<Box<dyn Remembered>>>> =
        const { RefCell::new(BTreeMap::new()) };
}

/// Begins with nothing, as a mod does that is just started.
pub(crate) fn clear() {
    KEPT.take();
    OPEN.take();
}

pub(crate) fn save() -> Vec<u8> {
    let saved: Vec<_> = OPEN.with_borrow(|open| {
        let open = open.iter();
        open.filter_map(|(key, value)| Some(((*key).to_owned(), value.as_ref()?.write())))
            .collect()
    });
    KEPT.with_borrow_mut(|kept| {
        // Those that were not asked for stay as they came.
        kept.saved.extend(saved);
        serde_json::to_vec(kept).expect("all of it is JSON already")
    })
}

/// # Panics
///
/// Panics when it is not what [`save`] gave, so that it is not written over.
pub(crate) fn load(bytes: &[u8]) {
    let kept = serde_json::from_slice(bytes)
        .expect("what was saved with this world is not from this version of kubers");
    OPEN.take();
    KEPT.set(kept);
}

/// What a guard is of.
#[derive(Debug, Clone)]
pub(crate) enum Key {
    Block { block: &'static str, place: Place },
    Mob(Mob),
}

impl Key {
    pub(crate) fn read(&self) -> Data {
        KEPT.with_borrow(|kept| match self {
            Self::Block { block, place } => {
                let there = kept.blocks.get(&host::dimension())?.get(place)?;
                (there.block == *block).then(|| there.data.clone())
            }
            Self::Mob(mob) => kept.mobs.get(mob).cloned(),
        })
        .unwrap_or_default()
    }

    fn write(&self, data: Data) {
        KEPT.with_borrow_mut(|kept| match self {
            Self::Block { block, place } => {
                let block = (*block).to_owned();
                let there = kept.blocks.entry(host::dimension()).or_default();
                there.insert(*place, OfBlock { block, data });
            }
            Self::Mob(mob) => {
                kept.mobs.insert(mob.clone(), data);
            }
        });
    }
}

/// The block somewhere is gone, or another one.
pub(crate) fn forget_block(place: Place) {
    let is_empty = KEPT.with_borrow(|kept| kept.blocks.is_empty());
    if !is_empty {
        KEPT.with_borrow_mut(|kept| {
            if let Some(there) = kept.blocks.get_mut(&host::dimension()) {
                there.remove(&place);
            }
        });
    }
}

pub(crate) fn forget_mob(mob: &Mob) {
    KEPT.with_borrow_mut(|kept| kept.mobs.remove(mob));
}

/// One of the mod's blocks or creatures, to be read and changed like its struct.
/// What is changed is kept when this goes.
pub struct Here<T> {
    value: T,
    key: Key,
    /// Writes down what is in the fields.
    keep: fn(&T, &mut Data),
    is_changed: bool,
}

impl<T> Here<T> {
    pub(crate) fn new(key: Key, value: T, keep: fn(&T, &mut Data)) -> Self {
        Self {
            value,
            key,
            keep,
            is_changed: false,
        }
    }
}

impl<T> Deref for Here<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> DerefMut for Here<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.is_changed = true;
        &mut self.value
    }
}

impl<T> Drop for Here<T> {
    fn drop(&mut self) {
        if self.is_changed {
            let mut data = Data::default();
            (self.keep)(&self.value, &mut data);
            // Most of those that nothing happened to are as they were.
            if data != Data::default() && data != self.key.read() {
                self.key.write(data);
            }
        }
    }
}

impl<T: fmt::Debug> fmt::Debug for Here<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.value.fmt(formatter)
    }
}

/// Something that the whole mod remembers: kept with the world, and handed on to
/// a new version of the mod.
///
/// ```
/// use kubers_mod::prelude::*;
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Default, Serialize, Deserialize)]
/// #[serde(default)]
/// struct Scores {
///     kills: u32,
/// }
///
/// static SCORES: Saved<Scores> = Saved::new("scores");
///
/// fn count(e: &mut Killed) {
///     let mut scores = SCORES.get();
///     scores.kills += 1;
///     e.player.show(&format!("{} so far", scores.kills));
/// }
/// ```
///
/// With `#[serde(default)]` on its type, what an older version of the mod did not
/// have yet gets its default. Places, players and creatures can be the keys of
/// maps in it.
pub struct Saved<T> {
    key: &'static str,
    of: PhantomData<fn() -> T>,
}

impl<T: Serialize + DeserializeOwned + Default + 'static> Saved<T> {
    /// One that is kept by this name, which no other of the mod has.
    #[must_use]
    pub const fn new(key: &'static str) -> Self {
        Self {
            key,
            of: PhantomData,
        }
    }

    /// Lends it, to be read and changed. The first time in a world, it is the
    /// default.
    ///
    /// # Panics
    ///
    /// Panics when it is lent already: give it back first, by letting go of the
    /// last one. It panics too when what was kept is something else, which then
    /// stays as it is.
    #[must_use]
    pub fn get(&self) -> Lent<T> {
        let key = self.key;
        let value = match OPEN.with_borrow_mut(|open| open.get_mut(key).map(Option::take)) {
            Some(Some(value)) => value
                .into_any()
                .downcast()
                .unwrap_or_else(|_| panic!("two are saved as \"{key}\"")),
            Some(None) => panic!("\"{key}\" is in use already"),
            None => Box::new(self.read()),
        };
        OPEN.with_borrow_mut(|open| open.insert(key, None));
        Lent {
            key,
            value: Some(value),
        }
    }

    fn read(&self) -> T {
        let kept = KEPT.with_borrow(|kept| kept.saved.get(self.key).cloned());
        kept.map_or_else(T::default, |kept| {
            serde_json::from_value(kept).unwrap_or_else(|error| {
                panic!(
                    "what was saved as \"{}\" is not what this version saves: {error}",
                    self.key
                )
            })
        })
    }
}

impl<T> fmt::Debug for Saved<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Saved({:?})", self.key)
    }
}

/// What [`Saved::get`] lends, until it goes.
#[derive(Debug)]
pub struct Lent<T: Serialize + 'static> {
    key: &'static str,
    /// Only none while it is given back.
    value: Option<Box<T>>,
}

impl<T: Serialize + 'static> Deref for Lent<T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.value.as_ref().expect("it is lent")
    }
}

impl<T: Serialize + 'static> DerefMut for Lent<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.value.as_mut().expect("it is lent")
    }
}

impl<T: Serialize + 'static> Drop for Lent<T> {
    fn drop(&mut self) {
        if let Some(value) = self.value.take() {
            OPEN.with_borrow_mut(|open| open.insert(self.key, Some(value)));
        }
    }
}
