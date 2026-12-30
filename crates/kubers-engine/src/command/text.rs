//! Words that commands show, written the way that the game writes text with
//! colors. They become plain text with the game's signs for these in it, so that
//! nothing gets to a game that could close it.

use super::Fault;
use super::words::Words;

/// The colors by the signs that stand for them, from 0 to f.
const COLORS: [&str; 16] = [
    "black",
    "dark_blue",
    "dark_green",
    "dark_aqua",
    "dark_red",
    "dark_purple",
    "gold",
    "gray",
    "dark_gray",
    "blue",
    "green",
    "aqua",
    "red",
    "light_purple",
    "yellow",
    "white",
];
const STYLES: [(&str, char); 5] = [
    ("obfuscated", 'k'),
    ("bold", 'l'),
    ("strikethrough", 'm'),
    ("underlined", 'n'),
    ("italic", 'o'),
];
/// Parts within parts, of which nobody needs more.
const DEEPEST: u32 = 16;

#[derive(Debug, Clone)]
enum Value {
    Text(String),
    List(Vec<Self>),
    Parts(Vec<(String, Self)>),
}

/// How text looks.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Style {
    color: Option<char>,
    is_on: [bool; STYLES.len()],
}

/// Text that is being put together.
#[derive(Debug, Default)]
struct Written {
    text: String,
    style: Style,
}

/// Reads the next word and all behind it as a text.
pub(super) fn text(words: &mut Words<'_>) -> Result<String, Fault> {
    words.next()?;
    let start = words.at();
    let value = value(words, DEEPEST)?;
    let mut written = Written::default();
    let wrong = |why: Wrong<'_>| match why {
        Wrong::Missing(what) => Fault::missing(&format!("texts with {what}")),
        Wrong::Invalid(what) => words.fault_at(start, format!("Invalid chat component: {what}")),
    };
    written.add(&value, Style::default()).map_err(wrong)?;
    Ok(written.text)
}

/// Why something is no text for the engine.
enum Wrong<'a> {
    Missing(&'a str),
    Invalid(&'a str),
}

fn value(words: &mut Words<'_>, deeper: u32) -> Result<Value, Fault> {
    if deeper == 0 {
        return Err(Fault::missing("texts with so many parts"));
    }
    words.spaces();
    if words.skip('[') {
        let mut all = Vec::new();
        each(words, ']', |words| {
            all.push(value(words, deeper - 1)?);
            Ok(())
        })?;
        return Ok(Value::List(all));
    }
    if words.skip('{') {
        let mut all = Vec::new();
        each(words, '}', |words| {
            let name = words.text()?;
            words.spaces();
            words.expect(':')?;
            all.push((name, value(words, deeper - 1)?));
            Ok(())
        })?;
        return Ok(Value::Parts(all));
    }
    let start = words.at();
    let text = words.text()?;
    if words.at() == start {
        return Err(words.fault("Expected value"));
    }
    Ok(Value::Text(text))
}

/// Reads what stands between commas, up to `end`.
fn each(
    words: &mut Words<'_>,
    end: char,
    mut read: impl FnMut(&mut Words<'_>) -> Result<(), Fault>,
) -> Result<(), Fault> {
    loop {
        words.spaces();
        if words.skip(end) {
            return Ok(());
        }
        read(words)?;
        words.spaces();
        if !words.skip(',') {
            return words.expect(end);
        }
    }
}

impl Written {
    fn put(&mut self, text: &str, style: Style) {
        if text.is_empty() {
            return;
        }
        if style != self.style {
            self.text.push_str("§r");
            let on = STYLES.iter().zip(style.is_on);
            let on = on.filter_map(|((_, sign), is_on)| is_on.then_some(*sign));
            for sign in style.color.into_iter().chain(on) {
                self.text.extend(['§', sign]);
            }
            self.style = style;
        }
        self.text.push_str(text);
    }

    /// Adds something that looks like what it is in, but for what it says.
    fn add<'a>(&mut self, value: &'a Value, mut style: Style) -> Result<(), Wrong<'a>> {
        let parts = match value {
            Value::Text(text) => {
                self.put(text, style);
                return Ok(());
            }
            Value::List(all) => {
                let Some((first, others)) = all.split_first() else {
                    return Err(Wrong::Invalid("an empty list"));
                };
                self.add(first, style)?;
                // The first is what all others are in.
                if let Value::Parts(parts) = first {
                    style = styled(parts, style)?;
                }
                return others.iter().try_for_each(|it| self.add(it, style));
            }
            Value::Parts(parts) => parts,
        };
        let style = styled(parts, style)?;
        let part = |name: &str| parts.iter().find(|(key, _)| key == name);
        match part("text") {
            Some((_, Value::Text(text))) => self.put(text, style),
            Some(_) => return Err(Wrong::Invalid("its text is none")),
            None => return Err(Wrong::Invalid("it has no text")),
        }
        match part("extra") {
            Some((_, Value::List(all))) => all.iter().try_for_each(|it| self.add(it, style)),
            Some(_) => Err(Wrong::Invalid("extra is no list")),
            None => Ok(()),
        }
    }
}

fn styled(parts: &[(String, Value)], mut style: Style) -> Result<Style, Wrong<'_>> {
    for (name, value) in parts {
        let is_plain = matches!(name.as_str(), "text" | "extra" | "type");
        if is_plain {
            continue;
        }
        let place = STYLES.iter().position(|(style, _)| style == name);
        match (name.as_str(), place, value) {
            (_, Some(place), Value::Text(is)) => {
                style.is_on[place] = match is.as_str() {
                    "true" | "1b" => true,
                    "false" | "0b" => false,
                    _ => return Err(Wrong::Invalid(name)),
                };
            }
            ("color", _, Value::Text(color)) if color.starts_with('#') => {
                return Err(Wrong::Missing("colors by number"));
            }
            ("color", _, Value::Text(color)) => {
                let number = COLORS.iter().position(|it| it == color);
                let number = number.and_then(|it| u32::try_from(it).ok());
                let sign = number.and_then(|it| char::from_digit(it, 16));
                style.color = Some(sign.ok_or(Wrong::Invalid(color))?);
            }
            _ => return Err(Wrong::Missing(name)),
        }
    }
    Ok(style)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(all: &str) -> Result<String, String> {
        let all = format!(" {all}");
        let mut words = Words::new(&all, true);
        let read = text(&mut words).map_err(|fault| fault.says)?;
        words.end().map_err(|fault| fault.says)?;
        Ok(read)
    }

    #[test]
    fn colors_and_styles_become_signs() {
        assert_eq!(read(r#""Hi there""#).unwrap(), "Hi there");
        assert_eq!(read(r#"{"text": "Hi", "color": "red"}"#).unwrap(), "§r§cHi");
        assert_eq!(
            read("[{text:'A',bold:true},' b',{text:C,bold:false}]").unwrap(),
            "§r§lA b§rC"
        );
        let nested = r#"{"text":"","color":"gold","extra":["x",{"text":"y","italic":true}]}"#;
        assert_eq!(read(nested).unwrap(), "§r§6x§r§6§oy");
    }

    #[test]
    fn what_makes_no_sense_or_is_missing_is_said() {
        assert!(
            read(r#"{"text":"a","color":"rad"}"#)
                .unwrap_err()
                .contains("rad")
        );
        assert!(read(r#"{"text":"a""#).unwrap_err().contains("Expected '}'"));
        assert!(read(r#"{"color":"red"}"#).unwrap_err().contains("no text"));
        assert!(
            read(r##"{"text":"a","color":"#ff0000"}"##)
                .unwrap_err()
                .contains("yet")
        );
        assert!(read(&"[".repeat(100_000)).unwrap_err().contains("so many"));
    }
}
