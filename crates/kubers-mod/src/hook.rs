//! Hooks: what a mod does before or after a method of the game, or of any mod
//! that is written in Java.

use crate::wire::{Reader, Writer};
use crate::{Block, Mob, Place, Player, Stack, dispatch, host};

/// Something that a method takes or gives, as far as mods can deal with it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Value {
    /// None at all: Java's `null`, or what a method gives that gives nothing.
    Nothing,
    /// Yes or no.
    Flag(bool),
    /// Any of Java's whole numbers.
    Whole(i64),
    /// Any of Java's other numbers.
    Decimal(f64),
    /// A text, that of a message, or the name of one of several choices.
    Text(String),
    /// Where something is, by its block.
    Place(Place),
    /// A creature.
    Mob(Mob),
    /// A player.
    Player(Player),
    /// A block, however it looks or is turned.
    Block(Block),
    /// Items.
    Items(Stack),
    /// Anything else, by the name of its class. It can only be handed on.
    Other(String),
}

/// A method being called that the mod has a hook in: see
/// [`Registry::hook`](crate::Registry::hook).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct HookCall {
    /// What the method belongs to, such as the creature that does something. It is
    /// [`Value::Nothing`] for a static one.
    pub this: Value,
    /// What the method takes, in order. A hook at its start may change it. What is
    /// to stay as it was is left alone.
    pub takes: Vec<Value>,
    /// What the method is about to give, for hooks at its end.
    pub gives: Option<Value>,
    pub(crate) answer: Option<Value>,
}

impl HookCall {
    /// Has the method give this. At its start, it does nothing else then.
    pub fn give(&mut self, value: impl Into<Value>) {
        self.answer = Some(value.into());
    }

    /// Has the method do nothing, for those that give nothing.
    pub fn cancel(&mut self) {
        self.answer = Some(Value::Nothing);
    }
}

/// Asks the mod, and gives whether it left an answer.
pub(crate) fn ask(about: &mut Reader<'_>) -> Option<bool> {
    let hook = about.text()?;
    let this = about.value()?;
    let many = about.number()?;
    let takes: Vec<_> = (0..many).map(|_| about.value()).collect::<Option<_>>()?;
    let gives = match about.number()? {
        0 => None,
        _ => Some(about.value()?),
    };
    let ask = dispatch::handlers().hooks.get(&hook).cloned()?;
    let before = takes.clone();
    let mut call = HookCall {
        this,
        takes,
        gives,
        answer: None,
    };
    ask(&mut call);
    // How many, or -1 for what the method gives.
    let (many, values) = match call.answer {
        Some(value) => (-1, vec![value]),
        None if call.takes == before => return Some(false),
        None => (i32::try_from(call.takes.len()).ok()?, call.takes),
    };
    let answer = Writer::default().number(many);
    host::answer(values.iter().fold(answer, Writer::value));
    Some(true)
}

impl Value {
    /// The place, when it is one.
    #[must_use]
    pub fn place(&self) -> Option<Place> {
        match self {
            Self::Place(place) => Some(*place),
            _ => None,
        }
    }

    /// The player, when it is one.
    #[must_use]
    pub fn player(&self) -> Option<&Player> {
        match self {
            Self::Player(player) => Some(player),
            _ => None,
        }
    }

    /// The creature, when it is one.
    #[must_use]
    pub fn mob(&self) -> Option<&Mob> {
        match self {
            Self::Mob(mob) => Some(mob),
            _ => None,
        }
    }

    /// The whole number, when it is one.
    #[must_use]
    pub fn whole(&self) -> Option<i64> {
        match self {
            Self::Whole(number) => Some(*number),
            _ => None,
        }
    }

    /// The number, when it is one that need not be whole.
    #[must_use]
    pub fn decimal(&self) -> Option<f64> {
        match self {
            Self::Decimal(number) => Some(*number),
            _ => None,
        }
    }

    /// The text, when it is one.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }
}

impl From<bool> for Value {
    fn from(flag: bool) -> Self {
        Self::Flag(flag)
    }
}

impl From<i64> for Value {
    fn from(number: i64) -> Self {
        Self::Whole(number)
    }
}

impl From<f64> for Value {
    fn from(number: f64) -> Self {
        Self::Decimal(number)
    }
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<Place> for Value {
    fn from(place: Place) -> Self {
        Self::Place(place)
    }
}

/// Values begin with a number for what they are. It is the same in `Value.java`.
impl Reader<'_> {
    fn value(&mut self) -> Option<Value> {
        Some(match self.number()? {
            0 => Value::Nothing,
            1 => Value::Flag(self.number()? != 0),
            2 => Value::Whole(self.long()?.cast_signed()),
            3 => Value::Decimal(f64::from_bits(self.long()?)),
            4 => Value::Text(self.text()?),
            5 => Value::Place(self.place()?),
            6 => Value::Mob(self.mob()?),
            7 => Value::Player(self.player()?),
            8 => Value::Block(self.text()?.into()),
            9 => Value::Items(Stack {
                item: self.text()?.into(),
                count: self.number()?.try_into().ok()?,
            }),
            _ => Value::Other(self.text()?),
        })
    }
}

impl Writer {
    fn value(self, value: &Value) -> Self {
        match value {
            Value::Nothing => self.number(0),
            Value::Flag(flag) => self.number(1).number((*flag).into()),
            Value::Whole(number) => self.number(2).long(number.cast_unsigned()),
            Value::Decimal(number) => self.number(3).long(number.to_bits()),
            Value::Text(text) => self.number(4).text(text),
            Value::Place(place) => self.number(5).place(*place),
            Value::Mob(mob) => self.number(6).id(mob.id).text(mob.kind().id()),
            Value::Player(player) => self.number(7).id(player.id).text(player.name()),
            Value::Block(block) => self.number(8).text(block.id()),
            Value::Items(stack) => self
                .number(9)
                .text(stack.item.id())
                .number(i32::try_from(stack.count).unwrap_or(i32::MAX)),
            Value::Other(class) => self.number(10).text(class),
        }
    }
}
