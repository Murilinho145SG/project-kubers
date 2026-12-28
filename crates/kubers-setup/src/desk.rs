//! What the window shows and does, without how it looks.

use std::path::Path;

use kubers_core::Help;

use crate::instances::{self, Instance};
use crate::launchers::{self, Launcher};
use crate::settings::Settings;
use crate::{Game, Setup, SetupError, Version};

pub(crate) struct Desk {
    setup: Setup,
    pub(crate) launchers: Vec<Launcher>,
    pub(crate) chosen: usize,
    pub(crate) rows: Vec<Row>,
    /// Whether the launcher has an older kubers, or a newer one.
    pub(crate) is_outdated: bool,
    pub(crate) news: Option<News>,
}

#[derive(Debug, Clone)]
pub(crate) struct Row {
    pub(crate) instance: Instance,
    pub(crate) game: Option<Game>,
}

/// What came of the last thing that the player did.
#[derive(Debug)]
pub(crate) enum News {
    TurnedOn(String),
    TurnedOff(String),
    Created(Row),
    Updated,
    NoLauncherThere,
    Failed(SetupError),
}

impl Row {
    /// Whether there is any use in turning kubers on.
    pub(crate) fn can_have_kubers(&self) -> bool {
        self.game
            .as_ref()
            .is_some_and(|game| game.help != Help::Nothing)
    }
}

impl Desk {
    pub(crate) fn new(setup: Setup, launchers: Vec<Launcher>) -> Self {
        let mut desk = Self {
            setup,
            launchers,
            chosen: 0,
            rows: Vec::new(),
            is_outdated: false,
            news: None,
        };
        // Someone with several has most of their instances in one of them.
        let count = |launcher: &Launcher| desk.read(launcher).map_or(0, |rows| rows.len());
        let counts: Vec<usize> = desk.launchers.iter().map(count).collect();
        let most = counts.iter().max();
        desk.chosen = counts
            .iter()
            .position(|count| Some(count) == most)
            .unwrap_or(0);
        desk.refresh();
        desk
    }

    pub(crate) fn launcher(&self) -> Option<&Launcher> {
        self.launchers.get(self.chosen)
    }

    pub(crate) fn versions(&self) -> &[Version] {
        &self.setup.versions
    }

    pub(crate) fn choose(&mut self, launcher: usize) {
        self.chosen = launcher;
        self.news = None;
        self.rows.clear();
        self.refresh();
    }

    pub(crate) fn search(&mut self) {
        self.launchers = launchers::find();
        self.choose(0);
    }

    /// Takes a launcher that is in a folder of the player's choice.
    pub(crate) fn add(&mut self, folder: &Path) {
        if let Some(launcher) = launchers::at(folder) {
            self.launchers.push(launcher);
            self.choose(self.launchers.len() - 1);
        } else {
            self.news = Some(News::NoLauncherThere);
        }
    }

    /// Reads the launcher's instances again. Those that were there stay in
    /// their places, for the player is looking at them.
    fn refresh(&mut self) {
        let before = std::mem::take(&mut self.rows);
        self.is_outdated = false;
        let Some(launcher) = self.launcher() else {
            return;
        };
        let read = self
            .read(launcher)
            .and_then(|rows| Ok((rows, launcher.is_outdated(&self.setup.kubers)?)));
        match read {
            Ok((mut rows, is_outdated)) => {
                rows.sort_by_key(|row| {
                    let folder = |other: &Row| other.instance.folder == row.instance.folder;
                    before.iter().position(folder)
                });
                self.rows = rows;
                self.is_outdated = is_outdated;
            }
            Err(error) => self.news = Some(News::Failed(error)),
        }
    }

    fn read(&self, launcher: &Launcher) -> Result<Vec<Row>, SetupError> {
        let settings = launcher.settings()?;
        let instances = instances::list(&launcher.instances(&settings), &settings)?;
        let mut rows: Vec<Row> = instances
            .into_iter()
            .map(|instance| self.row(instance))
            .collect();
        // Those that kubers can do nothing for go to the end.
        rows.sort_by_key(|row| (!row.instance.has_kubers, !row.can_have_kubers()));
        Ok(rows)
    }

    /// Whether the name is not enough to tell an instance from the others.
    pub(crate) fn has_namesake(&self, instance: &Instance) -> bool {
        let is_same = |row: &&Row| row.instance.name == instance.name;
        self.rows.iter().filter(is_same).count() > 1
    }

    fn row(&self, instance: Instance) -> Row {
        Row {
            game: (self.setup.describe)(&instance.folder),
            instance,
        }
    }

    pub(crate) fn switch(&mut self, instance: &Instance) {
        let name = instance.name.clone();
        self.act(|launcher, settings, kubers| {
            if instance.has_kubers {
                instances::turn_off(&instance.folder, settings)?;
                return Ok(News::TurnedOff(name));
            }
            launcher.install(kubers)?;
            instances::turn_on(&instance.folder, settings, &launcher.program())?;
            Ok(News::TurnedOn(name))
        });
    }

    /// Makes an instance that has kubers from the start.
    pub(crate) fn create(&mut self, name: &str, minecraft: &str) {
        let describe = self.setup.describe;
        self.act(|launcher, settings, kubers| {
            launcher.install(kubers)?;
            let folder = instances::create(&launcher.instances(settings), name, minecraft)?;
            instances::turn_on(&folder, settings, &launcher.program())?;
            Ok(News::Created(Row {
                game: describe(&folder),
                instance: Instance {
                    folder,
                    name: name.to_owned(),
                    has_kubers: true,
                },
            }))
        });
    }

    pub(crate) fn update(&mut self) {
        self.act(|launcher, _, kubers| {
            launcher.install(kubers)?;
            Ok(News::Updated)
        });
    }

    fn act(
        &mut self,
        action: impl FnOnce(&Launcher, &Settings, &Path) -> Result<News, SetupError>,
    ) {
        let Some(launcher) = self.launcher() else {
            return;
        };
        let result = if launcher.is_open() {
            Err(SetupError::LauncherOpen(launcher.name()))
        } else {
            launcher
                .settings()
                .and_then(|settings| action(launcher, &settings, &self.setup.kubers))
        };
        self.news = None;
        self.refresh();
        self.news = Some(result.unwrap_or_else(News::Failed));
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use kubers_core::Language;

    use super::*;

    fn describe(folder: &Path) -> Option<Game> {
        let is_old = folder.file_name()? == "Old";
        Some(Game {
            minecraft: "26.1.2".into(),
            loader: None,
            help: if is_old {
                Help::Nothing
            } else {
                Help::LoadsAll
            },
            mods: folder.join("minecraft/mods"),
        })
    }

    #[test]
    fn a_new_instance_has_kubers_until_it_is_turned_off() {
        let home = tempfile::tempdir().unwrap();
        // Not one that the person testing may have open.
        fs::write(home.path().join("multimc.cfg"), "").unwrap();
        let kubers = home.path().join("download");
        fs::write(&kubers, "program").unwrap();
        let setup = Setup {
            language: Language::English,
            kubers,
            describe,
            versions: Vec::new(),
        };
        let mut desk = Desk::new(setup, Vec::new());
        desk.add(&home.path().join("nowhere"));
        assert!(matches!(desk.news, Some(News::NoLauncherThere)));

        desk.add(home.path());
        desk.create("Old", "1.12.2");
        desk.create("Zoo", "26.1.2");
        assert!(matches!(&desk.news, Some(News::Created(row)) if row.instance.name == "Zoo"));
        assert!(home.path().join("kubers").is_dir());

        // The newest is on top.
        let old = desk.rows[1].instance.clone();
        assert_eq!((old.name.as_str(), old.has_kubers), ("Old", true));
        desk.switch(&old);
        assert!(matches!(desk.news, Some(News::TurnedOff(_))));
        assert!(desk.rows[0].instance.has_kubers && !desk.rows[1].instance.has_kubers);

        let zoo = desk.rows[0].instance.clone();
        desk.switch(&zoo);
        let rows = desk.rows.iter().map(|row| row.instance.name.as_str());
        assert_eq!(rows.collect::<Vec<_>>(), ["Zoo", "Old"]);
        assert!(!desk.has_namesake(&zoo));
        desk.create("Zoo", "26.1.2");
        assert!(desk.has_namesake(&zoo));
    }
}
