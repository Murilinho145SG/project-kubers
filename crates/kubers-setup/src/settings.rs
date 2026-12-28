//! The settings files of launchers, changed in place: what kubers does not
//! know in them stays as it is.
//!
//! There are two formats. Prism Launcher's is Qt's own and starts with
//! `[General]`; that of PolyMC and `MultiMC` has only lines, and other escapes.
//! Prism Launcher takes that one too.

use std::fmt::Write;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    Lines,
    Qt,
}

#[derive(Debug)]
pub(crate) struct Settings {
    format: Format,
    lines: Vec<String>,
}

impl Settings {
    pub(crate) fn parse(text: &str) -> Self {
        let lines: Vec<String> = text.lines().map(str::to_owned).collect();
        let is_qt = lines.iter().any(|line| line.trim() == "[General]");
        Self {
            format: if is_qt { Format::Qt } else { Format::Lines },
            lines,
        }
    }

    pub(crate) fn text(&self) -> String {
        self.lines.join("\n") + "\n"
    }

    /// The value of a key, empty when it is not there.
    pub(crate) fn get(&self, key: &str) -> String {
        let Some(line) = self.find(key) else {
            return String::new();
        };
        let raw = self.lines[line].split_once('=').map_or("", |(_, raw)| raw);
        match self.format {
            Format::Lines => unescape_line(raw.trim()),
            Format::Qt => unescape_qt(raw.trim()),
        }
    }

    pub(crate) fn is_on(&self, key: &str) -> bool {
        self.get(key) == "true"
    }

    pub(crate) fn set(&mut self, key: &str, value: &str) {
        let value = match self.format {
            Format::Lines => escape_line(value),
            Format::Qt => escape_qt(value),
        };
        let line = format!("{key}={value}");
        match self.find(key) {
            Some(at) => self.lines[at] = line,
            None => self.lines.insert(self.general().start, line),
        }
    }

    fn find(&self, key: &str) -> Option<usize> {
        self.general().find(|&at| {
            let name = self.lines[at].split_once('=').map(|(name, _)| name.trim());
            name == Some(key)
        })
    }

    /// The lines that are about the instance itself.
    fn general(&self) -> std::ops::Range<usize> {
        let is_section = |line: &String| line.trim_start().starts_with('[');
        let header = self
            .lines
            .iter()
            .position(|line| line.trim() == "[General]");
        let Some(start) = header.map(|header| header + 1) else {
            return 0..self.lines.len();
        };
        let length = self.lines[start..].iter().position(is_section);
        start..length.map_or(self.lines.len(), |length| start + length)
    }
}

fn unescape_line(raw: &str) -> String {
    let mut value = String::new();
    let mut characters = raw.chars();
    while let Some(character) = characters.next() {
        match character {
            // What follows is a comment.
            '#' => return value.trim_end().to_owned(),
            '\\' => match characters.next() {
                Some('n') => value.push('\n'),
                Some('t') => value.push('\t'),
                other => value.extend(other),
            },
            other => value.push(other),
        }
    }
    value
}

fn escape_line(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\t', "\\t")
        .replace('#', "\\#")
}

fn unescape_qt(raw: &str) -> String {
    // Two codes can make one character, so they are put together at the end.
    let mut units = Vec::new();
    let mut characters = raw.chars().peekable();
    while let Some(character) = characters.next() {
        let character = match character {
            '"' => continue,
            '\\' => match characters.next() {
                Some('n') => '\n',
                Some('t') => '\t',
                Some('r') => '\r',
                Some('x') => {
                    let mut code = 0_u16;
                    while let Some(digit) = characters.next_if(char::is_ascii_hexdigit) {
                        let digit = digit.to_digit(16).unwrap_or_default();
                        code = code << 4 | u16::try_from(digit).unwrap_or_default();
                    }
                    units.push(code);
                    continue;
                }
                Some(other) => other,
                None => break,
            },
            other => other,
        };
        units.extend_from_slice(character.encode_utf16(&mut [0; 2]));
    }
    String::from_utf16_lossy(&units)
}

fn escape_qt(value: &str) -> String {
    let mut raw = String::from("\"");
    let mut after_code = false;
    for character in value.chars() {
        // A digit right after a code would be read as a part of it.
        let is_plain = character.is_ascii() && !(after_code && character.is_ascii_hexdigit());
        after_code = false;
        match character {
            '"' | '\\' => raw.extend(['\\', character]),
            '\n' => raw.push_str("\\n"),
            '\t' => raw.push_str("\\t"),
            _ if is_plain => raw.push(character),
            _ => {
                for unit in character.encode_utf16(&mut [0; 2]) {
                    // Writing to a string cannot fail.
                    let _ = write!(raw, "\\x{unit:x}");
                }
                after_code = true;
            }
        }
    }
    raw.push('"');
    raw
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALUE: &str = r#"'/home/José/a #1; b, "c"\d/kubers' run --"#;

    #[test]
    fn values_come_back_as_they_were_and_the_rest_stays() {
        for before in [
            "name=A\nTotal=5\n",
            "[General]\nname=A\nTotal=5\n\n[UI]\nname=other\n",
        ] {
            let mut settings = Settings::parse(before);
            settings.set("WrapperCommand", VALUE);
            settings.set("name", "B\u{1f600}a");
            let after = Settings::parse(&settings.text());
            assert_eq!(after.get("WrapperCommand"), VALUE);
            assert_eq!(after.get("name"), "B\u{1f600}a");
            assert_eq!(after.get("Total"), "5");
            assert_eq!(after.get("missing"), "");
            assert!(
                after
                    .text()
                    .ends_with(before.split_once("Total").unwrap().1)
            );
        }
    }

    #[test]
    fn values_are_read_as_the_launchers_write_them() {
        let prism =
            Settings::parse("[General]\nname=\"S\\xe3o, Jos\\xe9\"\nOverrideCommands=true\n");
        assert_eq!(prism.get("name"), "São, José");
        assert!(prism.is_on("OverrideCommands"));
        let polymc = Settings::parse("name=a\\\\b \\#1 # said\r\n");
        assert_eq!(polymc.get("name"), "a\\b #1");
    }

    #[test]
    fn keys_go_to_their_own_section() {
        let mut settings = Settings::parse("[UI]\nx=1\n[General]\nname=A\n");
        settings.set("x", "2");
        assert_eq!(settings.text(), "[UI]\nx=1\n[General]\nx=\"2\"\nname=A\n");
    }
}
