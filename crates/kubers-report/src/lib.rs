//! Turns a [`Diagnosis`] or a [`Crash`] into text a player who has never read a stack
//! trace can act on: what is wrong, and what to do about it.

mod check;
mod crash;
mod english;
mod phrases;
mod portuguese;

use std::fmt::Write;

use kubers_core::{Crash, Diagnosis, Environment, Source};
use kubers_version::VersionRange;

use crate::phrases::Phrases;

/// How many mods are named before the rest are only counted.
const NAMED_AT_MOST: usize = 5;

/// The languages reports are written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    /// English.
    English,
    /// Brazilian Portuguese.
    Portuguese,
}

impl Language {
    /// The language of a POSIX locale such as `pt_BR.UTF-8`, English when
    /// there is no translation for it.
    #[must_use]
    pub fn from_locale(locale: &str) -> Self {
        if locale.starts_with("pt") {
            Self::Portuguese
        } else {
            Self::English
        }
    }

    fn phrases(self) -> &'static dyn Phrases {
        match self {
            Self::English => &english::English,
            Self::Portuguese => &portuguese::Portuguese,
        }
    }
}

/// Writes the report on a crash.
#[must_use]
pub fn render_crash(crash: &Crash, language: Language) -> String {
    let mut report = Report {
        text: String::new(),
        phrases: language.phrases(),
    };
    report.crash(crash);
    report.text
}

/// Says that the game was not opened, because kubers could not get its mods
/// ready.
#[must_use]
pub fn render_not_loaded(reason: &str, language: Language) -> String {
    let phrases = language.phrases();
    format!(
        "✗ {}\n  {}\n  → {}\n\n  {}\n",
        phrases.not_loaded(),
        phrases.why_not_opened(),
        phrases.check_connection(),
        phrases.detail(reason)
    )
}

/// Writes the report on a diagnosis.
#[must_use]
pub fn render(diagnosis: &Diagnosis, environment: &Environment, language: Language) -> String {
    let phrases = language.phrases();
    let mut report = Report {
        text: String::new(),
        phrases,
    };
    let guest = match &environment.guest {
        Some(guest) => format!(" + {}", guest.loader),
        None => String::new(),
    };
    report.line(
        0,
        &format!(
            "Minecraft {} · {} {}{guest} · {}",
            environment.minecraft,
            environment.loader,
            environment.loader_version,
            phrases.mods(diagnosis.checked),
        ),
    );
    report.blank();
    report.line(0, &phrases.verdict(diagnosis.problems.len()));
    for problem in &diagnosis.problems {
        report.blank();
        report.problem(problem);
    }
    if !diagnosis.warnings.is_empty() {
        report.blank();
        report.line(0, phrases.warnings_heading());
        for warning in &diagnosis.warnings {
            report.warning(warning);
        }
    }
    report.text
}

struct Report {
    text: String,
    phrases: &'static dyn Phrases,
}

impl Report {
    fn line(&mut self, indent: usize, text: &str) {
        // Writing to a string never fails.
        let _ = writeln!(self.text, "{:indent$}{text}", "");
    }

    fn blank(&mut self) {
        self.text.push('\n');
    }

    fn title(&mut self, text: &str) {
        self.line(0, &format!("✗ {text}"));
    }

    fn advice(&mut self, text: &str) {
        self.line(2, &format!("→ {text}"));
    }

    /// Tells what to download, and where to look for it.
    fn download(&mut self, name: &str, versions: &str) {
        self.advice(&self.phrases.install(name, versions));
        self.line(
            4,
            &format!("https://modrinth.com/mods?q={}", name.replace(' ', "+")),
        );
    }

    /// Where to find a mod, which for a bundled one is the file around it.
    fn place(&self, source: &Source) -> String {
        if source.is_bundled() {
            self.phrases.inside(&source.file)
        } else {
            source.file.clone()
        }
    }

    fn names<'a>(&self, names: impl ExactSizeIterator<Item = &'a str>) -> String {
        let rest = names.len().saturating_sub(NAMED_AT_MOST);
        let mut shown: Vec<_> = names.take(NAMED_AT_MOST).map(str::to_owned).collect();
        if rest > 0 {
            shown.push(self.phrases.and_more(rest));
        }
        shown.join(", ")
    }

    fn versions(&self, range: &VersionRange) -> String {
        phrases::versions(self.phrases, range)
    }
}

#[cfg(test)]
mod tests;
