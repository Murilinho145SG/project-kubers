//! Things that many mods need, ready to be used.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde::{Deserialize, Serialize};

use crate::{Place, now, random};

/// Has things wait before they can be done again, for each player, place or
/// whatever else `K` is. Can be remembered with the rest of a mod.
///
/// ```
/// # use kubers_mod::testing::Game;
/// # use kubers_mod::Mod;
/// use kubers_mod::kit::Cooldowns;
/// # struct Nothing;
/// # impl Mod for Nothing { fn start() -> Self { Self } }
/// # let mut game = Game::<Nothing>::new();
/// let mut spells = Cooldowns::default();
/// assert_eq!(spells.try_use("Ana", 5), Ok(()));
/// game.pass(20);
/// assert_eq!(spells.try_use("Ana", 5), Err(4));
/// assert_eq!(spells.try_use("Rui", 5), Ok(()));
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(bound(deserialize = "K: Ord + Deserialize<'de>"))]
pub struct Cooldowns<K: Ord>(BTreeMap<K, u64>);

impl<K: Ord> Default for Cooldowns<K> {
    fn default() -> Self {
        Self(BTreeMap::new())
    }
}

impl<K: Ord> Cooldowns<K> {
    /// Starts the wait of so many seconds, unless there is one already.
    ///
    /// # Errors
    ///
    /// Gives how many seconds are left when it is too early.
    pub fn try_use(&mut self, who: K, seconds: u32) -> Result<(), u64> {
        let now = now();
        self.0.retain(|_, over| *over > now);
        if let Some(over) = self.0.get(&who) {
            return Err((over - now).div_ceil(20));
        }
        self.0.insert(who, now + 20 * u64::from(seconds));
        Ok(())
    }
}

/// All places from one corner to the other, with both of them.
///
/// ```
/// use kubers_mod::Place;
/// use kubers_mod::kit::Area;
///
/// let middle = Place { x: 0, y: 64, z: 0 };
/// let area = Area::around(middle, 1);
/// assert_eq!(area.places().count(), 27);
/// assert!(area.contains(middle.offset(1, -1, 1)));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Area {
    low: Place,
    high: Place,
}

impl Area {
    /// The one between two corners, whichever they are.
    #[must_use]
    pub fn between(one: Place, other: Place) -> Self {
        let pick = |pick: fn(i32, i32) -> i32| Place {
            x: pick(one.x, other.x),
            y: pick(one.y, other.y),
            z: pick(one.z, other.z),
        };
        Self {
            low: pick(i32::min),
            high: pick(i32::max),
        }
    }

    /// The one that reaches so many blocks from a place, to every side.
    #[must_use]
    pub fn around(middle: Place, reach: u16) -> Self {
        let reach = i32::from(reach);
        Self::between(
            middle.offset(-reach, -reach, -reach),
            middle.offset(reach, reach, reach),
        )
    }

    /// Whether a place is in it.
    #[must_use]
    pub fn contains(self, place: Place) -> bool {
        (self.low.x..=self.high.x).contains(&place.x)
            && (self.low.y..=self.high.y).contains(&place.y)
            && (self.low.z..=self.high.z).contains(&place.z)
    }

    /// Its places, from below.
    pub fn places(self) -> impl Iterator<Item = Place> {
        let Self { low, high } = self;
        (low.y..=high.y).flat_map(move |y| {
            (low.z..=high.z).flat_map(move |z| (low.x..=high.x).map(move |x| Place { x, y, z }))
        })
    }
}

/// The places of the blocks that are of the same kind as the one here and touch
/// each other, at corners too: a vein of ore, or the wood of a tree. No more than
/// `most`, the nearest first. Nothing when it is out of reach.
#[must_use]
pub fn connected(start: Place, most: usize) -> Vec<Place> {
    let Some(kind) = start.block() else {
        return Vec::new();
    };
    let mut found = Vec::new();
    let mut seen = BTreeSet::from([start]);
    let mut next = VecDeque::from([start]);
    while let Some(place) = next.pop_front() {
        if found.len() == most {
            break;
        }
        if place.block().as_ref() != Some(&kind) {
            continue;
        }
        found.push(place);
        next.extend(
            Area::around(place, 1)
                .places()
                .filter(|near| seen.insert(*near)),
        );
    }
    found
}

/// Draws one of several things, each as likely as its number says next to the
/// others'. `None` when there is nothing to draw.
///
/// ```
/// use kubers_mod::kit::draw;
///
/// let prize = draw(&[(90, "coal"), (10, "diamond")]);
/// assert!(prize.is_some());
/// assert_eq!(draw(&[(0, "never"), (1, "always")]), Some(&"always"));
/// ```
#[must_use]
pub fn draw<T>(from: &[(u16, T)]) -> Option<&T> {
    let all: i32 = from.iter().map(|(share, _)| i32::from(*share)).sum();
    if all == 0 {
        return None;
    }
    let mut left = random(0..all);
    from.iter().find_map(|(share, thing)| {
        left -= i32::from(*share);
        (left < 0).then_some(thing)
    })
}

macro_rules! paints {
    ($($(#[$about:meta])* $name:ident $code:literal)*) => {
        /// Gives texts for players a color or a style.
        ///
        /// ```
        /// use kubers_mod::kit::Paint;
        ///
        /// let text = format!("You found a {}!", "diamond".aqua().bold());
        /// ```
        pub trait Paint: AsRef<str> {
            $($(#[$about])*
            #[must_use]
            fn $name(&self) -> String {
                paint(self.as_ref(), $code)
            })*
        }
    };
}

/// Puts one of the game's codes around a text.
fn paint(text: &str, code: char) -> String {
    const MARK: char = '\u{a7}';
    let is_style = matches!(code, 'l' | 'o' | 'n');
    let mut painted = format!("{MARK}{code}");
    let mut after_mark = false;
    for each in text.chars() {
        painted.push(each);
        // An end inside ends this one too, and a color inside all styles.
        if after_mark && (each == 'r' || is_style && each.is_ascii_hexdigit()) {
            painted.extend([MARK, code]);
        }
        after_mark = each == MARK;
    }
    painted.extend([MARK, 'r']);
    painted
}

paints! {
    /// In dark red.
    dark_red '4'
    /// In red.
    red 'c'
    /// In gold.
    gold '6'
    /// In yellow.
    yellow 'e'
    /// In dark green.
    dark_green '2'
    /// In green.
    green 'a'
    /// In aqua.
    aqua 'b'
    /// In blue.
    blue '9'
    /// In light purple.
    light_purple 'd'
    /// In purple.
    purple '5'
    /// In gray.
    gray '7'
    /// In dark gray.
    dark_gray '8'
    /// In bold letters.
    bold 'l'
    /// In slanted letters.
    italic 'o'
    /// With a line below.
    underline 'n'
}

impl<T: AsRef<str> + ?Sized> Paint for T {}

#[cfg(test)]
mod tests {
    use super::{Area, Paint, connected};
    use crate::testing::Game;
    use crate::{Block, Mod, Place};

    struct Nothing;

    impl Mod for Nothing {
        fn start() -> Self {
            Self
        }
    }

    #[test]
    fn a_vein_ends_where_its_ore_does() {
        const ORE: Block = Block::named("minecraft:coal_ore");
        let _game = Game::<Nothing>::new();
        let start = Place { x: 5, y: 10, z: 5 };
        let vein = [start, start.offset(1, 1, 0), start.offset(2, 1, 1)];
        for place in vein.into_iter().chain([start.offset(5, 0, 0)]) {
            assert_eq!(place.set_block(&ORE), Ok(()));
        }
        assert_eq!(connected(start, 64), vein);
        assert_eq!(connected(start, 2), vein[..2]);
        assert_eq!(connected(start.offset(0, 1000, 0), 64), []);
    }

    #[test]
    fn areas_do_not_care_which_corner_is_which() {
        let (one, other) = (Place { x: 3, y: 0, z: -1 }, Place { x: 1, y: 2, z: -1 });
        assert_eq!(Area::between(one, other), Area::between(other, one));
        assert_eq!(Area::between(one, other).places().count(), 9);
    }

    #[test]
    fn a_style_goes_on_after_one_inside() {
        let text = format!("a {} b", "x".bold()).red();
        assert_eq!(text, "§ca §lx§r§c b§r");
        assert_eq!("x".red().bold(), "§l§c§lx§r§l§r");
        assert_eq!("x".bold().red(), "§c§lx§r§c§r");
    }
}
