//! Things said in words that each game has in its own language, and in English
//! for whoever reads them where no game is.

use std::collections::HashMap;
use std::io::{Read, Seek};

use zip::ZipArchive;

use crate::catalog::Catalog;

const ENGLISH: &str = "assets/minecraft/lang/en_us.json";
/// What the names of those begin with that are ever said here.
const SAID: [&str; 7] = [
    "block.",
    "chat.",
    "commands.",
    "effect.",
    "entity.",
    "item.",
    "multiplayer.disconnect.",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Phrase {
    /// The same in all languages.
    Plain(String),
    /// What a game calls it, and what goes into it.
    Own(String, Vec<Phrase>),
}

impl Phrase {
    pub(crate) fn plain(text: impl Into<String>) -> Self {
        Self::Plain(text.into())
    }

    pub(crate) fn number(number: impl Copy + ToString) -> Self {
        Self::Plain(number.to_string())
    }

    pub(crate) fn own(name: impl Into<String>, with: impl Into<Vec<Self>>) -> Self {
        Self::Own(name.into(), with.into())
    }

    /// Something done to one, or to several of whom only the number is said. The
    /// game has words for either.
    pub(crate) fn of_all(
        name: &str,
        before: impl Into<Vec<Self>>,
        (first, count): (Self, usize),
        after: impl Into<Vec<Self>>,
    ) -> Self {
        let mut with = before.into();
        let (kind, whom) = match count {
            1 => ("single", first),
            _ => ("multiple", Self::number(count)),
        };
        with.push(whom);
        with.extend(after.into());
        Self::own(format!("{name}.{kind}"), with)
    }
}

/// How the game says things in English.
#[derive(Debug, Default)]
pub(crate) struct English(HashMap<String, String>);

impl English {
    /// Without them, things are said by their names.
    pub(crate) fn read(zip: &mut ZipArchive<impl Read + Seek>) -> Self {
        let file = zip.by_name(ENGLISH).ok();
        let words = file.and_then(|file| serde_json::from_reader(file).ok());
        let mut words: HashMap<String, String> = words.unwrap_or_default();
        words.retain(|name, _| SAID.iter().any(|said| name.starts_with(said)));
        Self(words)
    }

    pub(crate) fn say(&self, phrase: &Phrase) -> String {
        let (name, with) = match phrase {
            Phrase::Plain(text) => return text.clone(),
            Phrase::Own(name, with) => (name, with),
        };
        let mut with = with.iter().map(|it| self.say(it));
        let Some(form) = self.0.get(name) else {
            let with: Vec<_> = with.collect();
            return format!("{name} {}", with.join(" ")).trim_end().to_owned();
        };
        let mut parts = form.split("%s");
        let mut said = parts.next().unwrap_or_default().to_owned();
        for part in parts {
            said += &with.next().unwrap_or_default();
            said += part;
        }
        said
    }
}

/// What a game calls something of that name.
fn called(kind: &str, name: &str) -> String {
    format!("{kind}.{}", name.replace([':', '/'], "."))
}

impl Catalog {
    /// An item as the game says it, between brackets.
    pub(crate) fn item_phrase(&self, item: i32) -> Phrase {
        let name = self.item(item).unwrap_or_default();
        let as_item = called("item", name);
        // Some have both, and then it is this one.
        let is_block = !self.english.0.contains_key(&as_item) && self.placed_by(item).is_some();
        let called = if is_block {
            called("block", name)
        } else {
            as_item
        };
        Phrase::own("chat.square_brackets", [Phrase::own(called, [])])
    }

    /// Something else, such as an effect.
    pub(crate) fn phrase(kind: &str, name: &str) -> Phrase {
        Phrase::own(called(kind, name), [])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_puts_everything_in_its_place() {
        let words = [("commands.give", "Gave %s %s to %s"), ("item.a", "Apple")];
        let words = words.map(|(name, form)| (name.to_owned(), form.to_owned()));
        let english = English(words.into());
        let with = [
            Phrase::number(5),
            Phrase::own("item.a", []),
            Phrase::plain("Ana %s"),
        ];
        let said = english.say(&Phrase::own("commands.give", with));
        assert_eq!(said, "Gave 5 Apple to Ana %s");
        let unknown = Phrase::own("commands.x", [Phrase::plain("Ana")]);
        assert_eq!(english.say(&unknown), "commands.x Ana");
    }
}
