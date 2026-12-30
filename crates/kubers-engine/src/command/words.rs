//! Reads the words of a command as the game does, and says what is wrong with
//! them the way that it does.

use super::Fault;
use crate::catalog::with_origin;

pub(super) const UNKNOWN: &str = "Unknown or incomplete command. See below for error";
const INCORRECT: &str = "Incorrect argument for command";

/// A command, up to where it has been read.
#[derive(Debug, Clone)]
pub(super) struct Words<'a> {
    all: &'a str,
    at: usize,
    /// Whether signs such as `@a` may stand for players.
    pub(super) may_select: bool,
}

/// One of the three numbers of a position.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Part {
    There(f64),
    /// So far from where the command is run.
    FromHere(f64),
}

/// Where something is to be.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Position([Part; 3]);

impl Position {
    pub(super) const HERE: Self = Self([Part::FromHere(0.0); 3]);

    pub(super) fn from(&self, here: [f64; 3]) -> [f64; 3] {
        let mut there = here;
        for (at, part) in there.iter_mut().zip(self.0) {
            *at = match part {
                Part::There(there) => there,
                Part::FromHere(far) => *at + far,
            };
        }
        there
    }
}

impl<'a> Words<'a> {
    pub(super) fn new(all: &'a str, may_select: bool) -> Self {
        Self {
            all,
            at: 0,
            may_select,
        }
    }

    pub(super) fn rest(&self) -> &'a str {
        &self.all[self.at..]
    }

    pub(super) fn at(&self) -> usize {
        self.at
    }

    pub(super) fn has_more(&self) -> bool {
        !self.rest().is_empty()
    }

    /// Something that is wrong where this has been read to.
    pub(super) fn fault(&self, says: impl Into<String>) -> Fault {
        self.fault_at(self.at, says)
    }

    pub(super) fn fault_at(&self, at: usize, says: impl Into<String>) -> Fault {
        /// How many letters before it are shown.
        const BEFORE: usize = 10;
        let (before, after) = self.all.split_at(at);
        let letters = before.chars().count();
        let shown: String = before
            .chars()
            .skip(letters.saturating_sub(BEFORE))
            .collect();
        let more = if letters > BEFORE { "..." } else { "" };
        Fault::new(format!("{}\n{more}{shown}{after}<--[HERE]", says.into()))
    }

    /// Goes on to the next word, which there has to be.
    pub(super) fn next(&mut self) -> Result<(), Fault> {
        match self.rest().chars().next() {
            None => Err(self.fault(UNKNOWN)),
            Some(' ') => {
                self.at += 1;
                Ok(())
            }
            Some(_) => {
                Err(self.fault("Expected whitespace to end one argument, but found trailing data"))
            }
        }
    }

    /// Nothing more may come.
    pub(super) fn end(mut self) -> Result<(), Fault> {
        if !self.has_more() {
            return Ok(());
        }
        self.next()?;
        Err(self.fault(INCORRECT))
    }

    pub(super) fn all_while(&mut self, is_part: impl Fn(char) -> bool) -> &'a str {
        let rest = self.rest();
        let length = rest.find(|letter| !is_part(letter)).unwrap_or(rest.len());
        self.at += length;
        &rest[..length]
    }

    pub(super) fn skip(&mut self, letter: char) -> bool {
        let is_there = self.rest().starts_with(letter);
        if is_there {
            self.at += letter.len_utf8();
        }
        is_there
    }

    pub(super) fn expect(&mut self, letter: char) -> Result<(), Fault> {
        let is_there = self.skip(letter);
        let fault = || self.fault(format!("Expected '{letter}'"));
        is_there.then_some(()).ok_or_else(fault)
    }

    pub(super) fn spaces(&mut self) {
        self.all_while(char::is_whitespace);
    }

    /// All until the next space.
    pub(super) fn word(&mut self) -> Result<&'a str, Fault> {
        self.next()?;
        Ok(self.all_while(|letter| letter != ' '))
    }

    /// The next word, which is one of these.
    pub(super) fn one_of<T: Copy>(&mut self, all: &[(&str, T)]) -> Result<T, Fault> {
        let mut words = self.clone();
        let word = words.word()?;
        let at = self.at + 1;
        let one = all.iter().find(|(name, _)| *name == word);
        let (_, one) = one.ok_or_else(|| self.fault_at(at, INCORRECT))?;
        *self = words;
        Ok(*one)
    }

    /// The same, if there is one more.
    pub(super) fn one_of_or<T: Copy>(&mut self, all: &[(&str, T)], usual: T) -> Result<T, Fault> {
        if self.has_more() {
            self.one_of(all)
        } else {
            Ok(usual)
        }
    }

    /// Whether the next word is that one, which is then behind.
    pub(super) fn skip_word(&mut self, word: &str) -> bool {
        let mut words = self.clone();
        let is_it = words.word().is_ok_and(|there| there == word);
        if is_it {
            *self = words;
        }
        is_it
    }

    /// All that comes, as it is.
    pub(super) fn message(&mut self) -> Result<&'a str, Fault> {
        self.next()?;
        Ok(self.all_while(|_| true))
    }

    /// The name of something in the game, with its origin.
    pub(super) fn name(&mut self) -> Result<String, Fault> {
        let is_part = |letter: char| {
            letter.is_ascii_lowercase() || letter.is_ascii_digit() || "_:/.-".contains(letter)
        };
        let name = self.all_while(is_part);
        if name.is_empty() || name.matches(':').count() > 1 {
            return Err(self.fault("Invalid ID"));
        }
        Ok(with_origin(name))
    }

    fn number<T: std::str::FromStr>(&mut self, kind: &str) -> Result<T, Fault> {
        let at = self.at;
        let number = self.all_while(|letter| letter.is_ascii_digit() || ".-".contains(letter));
        if number.is_empty() {
            return Err(self.fault(format!("Expected {kind}")));
        }
        let wrong = |_| self.fault_at(at, format!("Invalid {kind} '{number}'"));
        number.parse().map_err(wrong)
    }

    pub(super) fn whole(&mut self) -> Result<i32, Fault> {
        self.number("integer")
    }

    pub(super) fn decimal(&mut self) -> Result<f64, Fault> {
        self.number("double")
    }

    /// The next word, a whole number that is not outside of what is allowed.
    pub(super) fn whole_in(&mut self, [least, most]: [i32; 2]) -> Result<i32, Fault> {
        self.next()?;
        let at = self.at;
        let number = self.whole()?;
        let wrong = if number < least {
            format!("Integer must not be less than {least}: found {number}")
        } else if number > most {
            format!("Integer must not be more than {most}: found {number}")
        } else {
            return Ok(number);
        };
        Err(self.fault_at(at, wrong))
    }

    /// The next word, a number that is not outside of what is allowed.
    pub(super) fn float_in(&mut self, [least, most]: [f32; 2]) -> Result<f32, Fault> {
        self.next()?;
        let at = self.at;
        let number: f32 = self.number("float")?;
        let wrong = if number < least {
            format!("Float must not be less than {least:.1}: found {number:?}")
        } else if number > most {
            format!("Float must not be more than {most:.1}: found {number:?}")
        } else {
            return Ok(number);
        };
        Err(self.fault_at(at, wrong))
    }

    /// The next word, a time in ticks.
    pub(super) fn ticks(&mut self, least: i32) -> Result<i32, Fault> {
        self.next()?;
        let number: f32 = self.number("float")?;
        let ticks = match self.all_while(|letter| letter.is_ascii_alphanumeric()) {
            "" | "t" => 1.0,
            "s" => 20.0,
            "d" => 24_000.0,
            _ => return Err(self.fault("Invalid unit")),
        };
        #[expect(clippy::cast_possible_truncation, reason = "too much becomes the most")]
        let ticks = (number * ticks).round() as i32;
        if ticks < least {
            return Err(self.fault(format!(
                "The tick count must not be less than {least}: found {ticks}"
            )));
        }
        Ok(ticks)
    }

    /// Whether what comes next is a position rather than a name.
    pub(super) fn is_position(&self) -> bool {
        let next = self.rest().trim_start().chars().next();
        next.is_some_and(|letter| letter.is_ascii_digit() || "~^-.".contains(letter))
    }

    /// The next three words, for somewhere within a block.
    pub(super) fn position(&mut self) -> Result<Position, Fault> {
        self.three("Expected a coordinate", |words, axis| {
            let from = words.at;
            let number = words.decimal()?;
            // Whole numbers mean the middle of a block, but not of its height.
            let is_whole = !words.all[from..words.at].contains('.');
            Ok(if is_whole && axis != 1 {
                number + 0.5
            } else {
                number
            })
        })
    }

    /// The next three words, for how far something is around a position.
    pub(super) fn distances(&mut self) -> Result<Position, Fault> {
        self.three("Expected a coordinate", |words, _| words.decimal())
    }

    /// The next three words, for a whole block.
    pub(super) fn block_position(&mut self) -> Result<Position, Fault> {
        self.three("Expected a block position", |words, _| {
            words.whole().map(f64::from)
        })
    }

    fn three(
        &mut self,
        missing: &str,
        read: impl Fn(&mut Self, usize) -> Result<f64, Fault>,
    ) -> Result<Position, Fault> {
        self.next()?;
        let start = self.at;
        let mut parts = [Part::FromHere(0.0); 3];
        for (axis, part) in parts.iter_mut().enumerate() {
            if axis > 0 && !self.skip(' ') {
                return Err(self.fault_at(start, "Incomplete (expected 3 coordinates)"));
            }
            *part = match self.rest().chars().next() {
                None => return Err(self.fault(missing)),
                Some('^') => return Err(Fault::missing("positions with ^")),
                Some('~') => {
                    self.at += 1;
                    let is_alone = self.rest().is_empty() || self.rest().starts_with(' ');
                    Part::FromHere(if is_alone { 0.0 } else { self.decimal()? })
                }
                Some(_) => Part::There(read(self, axis)?),
            };
        }
        Ok(Position(parts))
    }

    /// Text between two quotes, or a plain word.
    pub(super) fn text(&mut self) -> Result<String, Fault> {
        let Some(quote @ ('"' | '\'')) = self.rest().chars().next() else {
            let is_part = |letter: char| letter.is_ascii_alphanumeric() || "_-.+".contains(letter);
            return Ok(self.all_while(is_part).to_owned());
        };
        self.at += 1;
        let mut text = String::new();
        loop {
            let Some(letter) = self.rest().chars().next() else {
                return Err(self.fault("Unclosed quoted string"));
            };
            self.at += letter.len_utf8();
            match letter {
                _ if letter == quote => return Ok(text),
                '\\' => text.push(self.escaped()?),
                _ => text.push(letter),
            }
        }
    }

    /// What stands behind a backslash.
    fn escaped(&mut self) -> Result<char, Fault> {
        let letter = self.rest().chars().next().unwrap_or(' ');
        let wrong = self.fault(format!(
            "Invalid escape sequence '\\{letter}' in quoted string"
        ));
        self.at += if self.has_more() {
            letter.len_utf8()
        } else {
            0
        };
        match letter {
            '\\' | '"' | '\'' => Ok(letter),
            'n' => Ok('\n'),
            's' => Ok(' '),
            'u' => {
                let number = self.rest().get(..4);
                let letter = number.and_then(|it| u32::from_str_radix(it, 16).ok());
                let letter = letter.and_then(char::from_u32).ok_or(wrong)?;
                self.at += 4;
                Ok(letter)
            }
            _ => Err(wrong),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn says<T: std::fmt::Debug>(result: Result<T, Fault>) -> String {
        result.unwrap_err().says
    }

    #[test]
    fn faults_show_where_they_are_as_in_the_game() {
        let mut words = Words::new("give everyone stone 0", true);
        for _ in 0..2 {
            words.at = words.all.rfind(' ').unwrap();
        }
        assert_eq!(
            says(words.whole_in([1, 9])),
            "Integer must not be less than 1: found 0\n...one stone 0<--[HERE]"
        );
        let words = Words {
            at: 2,
            ..Words::new("tp", true)
        };
        assert_eq!(
            says(words.clone().next()),
            format!("{UNKNOWN}\ntp<--[HERE]")
        );
        // Between two letters, however long these are.
        let words = Words::new("ação é", true);
        assert_eq!(
            says::<()>(Err(words.fault_at(6, "No"))),
            "No\nação é<--[HERE]"
        );
    }

    #[test]
    fn positions_are_there_or_from_here() {
        let mut words = Words::new(" 1 2 -3.5", true);
        let there = words.position().unwrap();
        assert_eq!(there.from([9.0; 3]), [1.5, 2.0, -3.5]);
        let mut words = Words::new(" ~ ~-1.5 7", true);
        let there = words.block_position().unwrap();
        assert_eq!(there.from([9.0; 3]), [9.0, 7.5, 7.0]);
        let mut words = Words::new(" 1 2", true);
        assert!(says(words.position()).starts_with("Incomplete (expected 3"));
        let mut words = Words::new(" 1.5 2 3", true);
        assert!(says(words.block_position()).starts_with("Invalid integer '1.5'"));
    }

    #[test]
    fn times_have_units() {
        let ticks = |text| Words::new(text, true).ticks(0);
        assert_eq!(ticks(" 1.5s"), Ok(30));
        assert_eq!(ticks(" 1d"), Ok(24_000));
        assert_eq!(ticks(" 7"), Ok(7));
        assert!(says(ticks(" 7h")).starts_with("Invalid unit"));
        assert!(says(ticks(" -7")).starts_with("The tick count"));
    }

    #[test]
    fn quoted_words_may_hold_anything() {
        let mut words = Words::new(r#""a \"b\" \u0063" rest"#, true);
        assert_eq!(words.text().unwrap(), "a \"b\" c");
        assert_eq!(words.rest(), " rest");
        assert!(Words::new("'never", true).text().is_err());
        assert!(Words::new(r#""\u12"#, true).text().is_err());
    }
}
