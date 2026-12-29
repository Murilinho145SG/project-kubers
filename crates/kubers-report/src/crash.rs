//! The words for why the game stopped.

use kubers_core::{Crash, Culprit, Finding, Platform};
use kubers_version::Placement;

use crate::Report;

impl Report {
    pub(crate) fn crash(&mut self, crash: &Crash) {
        let phrases = self.phrases;
        if crash.findings.is_empty() {
            self.title(phrases.unknown_crash());
        } else {
            self.line(0, phrases.crash_heading());
        }
        for finding in &crash.findings {
            self.blank();
            self.finding(finding);
        }
        if let Some(technical) = &crash.technical {
            self.blank();
            self.line(2, &phrases.detail(technical));
        }
        if crash.findings.is_empty() {
            self.advice(phrases.ask_for_help());
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one short arm for each kind of finding"
    )]
    fn finding(&mut self, finding: &Finding) {
        let phrases = self.phrases;
        match finding {
            Finding::IncompleteGame { missing } => {
                self.title(&phrases.incomplete_game(missing.len()));
                let names = missing.iter().filter_map(|file| file.file_name()?.to_str());
                let names: Vec<_> = names.collect();
                let names = self.names(names.into_iter());
                self.line(2, &phrases.detail(&names));
                self.advice(phrases.download_game());
            }
            Finding::MissingLibrary {
                library,
                is_known,
                used_by,
            } => {
                if *is_known {
                    self.title(&phrases.missing(library));
                } else {
                    self.title(&phrases.missing_unknown(library));
                }
                self.needed_by_culprits(used_by);
                if *is_known {
                    self.download(library, phrases.for_your_game());
                } else {
                    self.advice(phrases.see_mod_page());
                }
            }
            Finding::OtherPlatformVersion { platform, mods } => {
                let name = match platform {
                    Platform::Minecraft => "Minecraft".to_owned(),
                    Platform::Loader(loader) => loader.to_string(),
                };
                self.title(&phrases.made_for_other(mods.len(), &name));
                self.culprits(mods);
                self.advice(&phrases.update_these(&name));
            }
            Finding::ClientOnly { mods } => {
                self.title(&phrases.client_only(mods.len()));
                self.culprits(mods);
                self.advice(phrases.take_off_server());
            }
            Finding::OtherModVersion { with, mods } => {
                self.title(&phrases.made_for_other(mods.len(), &with.name));
                self.culprits(mods);
                self.culprit(with);
                self.advice(&phrases.update_both(&with.name));
            }
            Finding::TooOldOrMissing {
                id,
                at_least,
                installed,
                needed_by,
            } => {
                let (id, versions) = (id.as_str(), phrases.or_newer(at_least));
                match installed {
                    Some(version) => {
                        self.title(&phrases.wrong_version(id, version, Placement::TooOld));
                    }
                    None => self.title(&phrases.missing(id)),
                }
                self.line(
                    2,
                    &format!("• {}", phrases.asks(&needed_by.name, &versions)),
                );
                match installed {
                    Some(_) => self.advice(&phrases.replace(id, &versions, Placement::TooOld)),
                    None => self.download(id, &versions),
                }
            }
            Finding::FailedToLoad { by, message } => {
                self.title(&phrases.failed_to_load(&by.name));
                self.file(by);
                for line in message.lines() {
                    self.line(2, &phrases.detail(line));
                }
                self.advice(&phrases.update_or_remove(handle(by)));
            }
            Finding::FailedMixin { by } => {
                self.title(&phrases.failed_mixin(&by.name));
                self.file(by);
                self.advice(&phrases.update_or_remove(handle(by)));
            }
            Finding::Suspect { main, surfaced_in } => {
                self.title(&phrases.suspect(&main.name));
                self.file(main);
                if let Some(library) = surfaced_in {
                    self.line(2, &phrases.surfaced_in(&library.name, &main.name));
                }
                self.advice(phrases.try_again());
                self.advice(&phrases.update_or_remove(handle(main)));
            }
            Finding::ChangedGameCode { by } => {
                self.title(phrases.changed_game_code());
                self.culprits(by);
                self.advice(phrases.remove_one_by_one());
            }
            Finding::BrokenThing { thing, by } => {
                self.title(&phrases.broken_thing(thing, &by.name));
                self.file(by);
                self.advice(&phrases.update_or_report(handle(by)));
            }
            Finding::OutOfMemory { limit } => {
                self.title(&phrases.out_of_memory(limit.map(gibibytes).as_deref()));
                self.advice(phrases.give_more_memory());
            }
            Finding::OldJava { needed } => {
                self.title(&phrases.old_java(*needed));
                self.advice(&phrases.pick_java(*needed));
            }
            Finding::Native {
                library,
                is_graphics: true,
            } => {
                self.title(phrases.graphics_crash());
                self.line(2, &phrases.detail(library));
                self.advice(phrases.update_graphics());
            }
            Finding::Native {
                library,
                is_graphics: false,
            } => {
                self.title(&phrases.native_crash(library));
                self.advice(phrases.ask_for_help());
            }
            Finding::NoSystemMemory => {
                self.title(phrases.no_system_memory());
                self.advice(phrases.close_programs());
            }
            Finding::Killed => {
                self.title(phrases.killed());
                self.advice(phrases.close_programs());
            }
        }
    }

    fn needed_by_culprits(&mut self, mods: &[Culprit]) {
        let names = self.names(mods.iter().map(|each| each.name.as_str()));
        self.line(2, &self.phrases.needed_by(&names));
    }

    fn culprits(&mut self, mods: &[Culprit]) {
        for each in mods {
            self.culprit(each);
        }
    }

    fn culprit(&mut self, each: &Culprit) {
        let place = each
            .source
            .as_ref()
            .map(|source| format!(" — {}", self.place(source)));
        self.line(2, &format!("• {}{}", each.name, place.unwrap_or_default()));
    }

    fn file(&mut self, each: &Culprit) {
        if let Some(source) = &each.source {
            self.line(2, &self.phrases.file(&self.place(source)));
        }
    }
}

/// What the player has to act on: for a bundled mod, the file around it,
/// since the mod itself is nowhere to be seen.
fn handle(culprit: &Culprit) -> &str {
    match &culprit.source {
        Some(source) if source.is_bundled() => &source.file,
        _ => &culprit.name,
    }
}

/// Shows mebibytes the way players set them: `4 GB`, `2.5 GB`.
fn gibibytes(mebibytes: u64) -> String {
    let tenths = (mebibytes * 10 + 512) / 1024;
    match tenths % 10 {
        0 => format!("{} GB", tenths / 10),
        rest => format!("{}.{rest} GB", tenths / 10),
    }
}
