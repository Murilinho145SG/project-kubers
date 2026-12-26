//! The words for what is wrong before the game opens.

use kubers_core::{Demand, ModId, Platform, Problem, Remedy, Warning};

use crate::{NAMED_AT_MOST, Report};

/// What a player finds a missing mod under. Most go by their identifier, but
/// searching for this one's leads to Fabric API itself, which is no use to
/// `NeoForge`.
fn known_as(id: &ModId) -> &str {
    match id.as_str() {
        "fabric_api" => "Forgified Fabric API",
        id => id,
    }
}

impl Report {
    pub(crate) fn problem(&mut self, problem: &Problem) {
        let phrases = self.phrases;
        match problem {
            Problem::Missing {
                id,
                demands,
                remedy,
                blocked,
            } => {
                let name = known_as(id);
                self.title(&phrases.missing(name));
                self.demands(demands, *blocked);
                match remedy {
                    Remedy::Install(range) => {
                        self.download(name, &self.versions(range));
                    }
                    Remedy::NoneFits => self.advice(&phrases.none_fits(name)),
                }
            }
            Problem::WrongVersion {
                installed,
                placement,
                demands,
                remedy,
                blocked,
            } => {
                self.title(&phrases.wrong_version(&installed.name, &installed.version, *placement));
                self.line(2, &phrases.file(&self.place(&installed.source)));
                self.demands(demands, *blocked);
                self.advice(&match remedy {
                    Remedy::Install(range) => {
                        phrases.replace(&installed.name, &self.versions(range), *placement)
                    }
                    Remedy::NoneFits => phrases.none_fits(&installed.name),
                });
            }
            Problem::WrongPlatform {
                platform,
                installed,
                demands,
                blocked,
            } => {
                let name = match platform {
                    Platform::Minecraft => "Minecraft".to_owned(),
                    Platform::Loader(loader) => loader.to_string(),
                };
                self.title(&phrases.wrong_platform(demands.len(), &name, installed));
                self.demands(demands, *blocked);
                self.advice(&match platform {
                    Platform::Minecraft => phrases.match_minecraft(installed),
                    Platform::Loader(_) => phrases.match_loader(&name),
                });
            }
            Problem::Incompatible { by, with, reason } => {
                self.title(&phrases.incompatible(&by.name, &with.name));
                self.line(2, &phrases.file(&self.place(&by.source)));
                self.line(2, &phrases.file(&self.place(&with.source)));
                // Some mods put a translation key here instead of words.
                if let Some(reason) = reason.as_deref().filter(|reason| reason.contains(' ')) {
                    self.line(2, &phrases.reason(reason));
                }
                self.advice(phrases.keep_one());
            }
            Problem::ForeignLoader {
                jar,
                installed,
                needed_by,
                blocked,
            } => {
                let loaders: Vec<_> = jar.loaders.iter().map(ToString::to_string).collect();
                self.title(&phrases.foreign(&jar.file, &loaders.join("/")));
                if !needed_by.is_empty() {
                    let names = self.names(needed_by.iter().map(|each| each.name.as_str()));
                    self.line(2, &phrases.needed_by(&names));
                }
                self.blocked(*blocked);
                self.advice(&phrases.match_foreign(&installed.to_string()));
            }
            Problem::Unreadable(jar) => {
                self.title(&phrases.unreadable(&jar.file));
                self.line(2, &phrases.detail(&jar.reason));
                self.advice(phrases.download_again());
            }
        }
    }

    pub(crate) fn warning(&mut self, warning: &Warning) {
        let phrases = self.phrases;
        let text = match warning {
            Warning::Duplicate { used, ignored } => {
                phrases.duplicate(&used.name, &used.source.file, &ignored.join(", "))
            }
            Warning::Discouraged { by, with } => phrases.discouraged(&by.name, &with.name),
            Warning::NotAMod { file } => phrases.not_a_mod(file),
        };
        self.line(0, &format!("⚠ {text}"));
    }

    fn demands(&mut self, demands: &[Demand], blocked: usize) {
        for demand in demands.iter().take(NAMED_AT_MOST) {
            let versions = self.versions(&demand.range);
            self.line(
                2,
                &format!("• {}", self.phrases.asks(&demand.by.name, &versions)),
            );
        }
        if let Some(rest) = demands
            .len()
            .checked_sub(NAMED_AT_MOST)
            .filter(|rest| *rest > 0)
        {
            self.line(2, &format!("• {}", self.phrases.and_more(rest)));
        }
        self.blocked(blocked);
    }

    fn blocked(&mut self, blocked: usize) {
        if blocked > 0 {
            self.line(2, &self.phrases.blocked(blocked));
        }
    }
}
