//! Finding mods and modpacks, and making an instance out of a modpack.

use std::fs;
use std::path::{Path, PathBuf};

use kubers_core::{Help, Kind, Loader};
use kubers_launcher::{Answer, Backend, ByHand, Failure, Found, Job, Search, Stage, Within};
use kubers_market::{Games, ModFile, Target};
use kubers_net::Download;
use kubers_pack::{Files, Pack};

use super::{Desk, fail, offer};
use crate::setup::help;

/// What a mod's name ends in while it is off, as in the library.
const OFF: &str = ".disabled";
/// From this many mods on, the usual memory is too little.
const MANY: usize = 100;
const MORE_MEMORY: u32 = 6144;

impl Desk {
    /// What most players have, for the version to offer first.
    pub(super) fn find_popular(&self) -> Answer<Vec<Found>> {
        let targets = self.games(None)?.into_iter().take(1).collect();
        self.find_for(Kind::Mod, targets, &Search::default(), 0)
    }

    pub(super) fn find(&self, search: &Search, skip: usize) -> Answer<Vec<Found>> {
        let (kind, targets) = match &search.within {
            Within::Instance(folder) => (Kind::Mod, vec![self.target(folder)?]),
            Within::Version(minecraft) => (Kind::Pack, self.games(minecraft.as_deref())?),
        };
        self.find_for(kind, targets, search, skip)
    }

    fn find_for(
        &self,
        kind: Kind,
        targets: Vec<Target>,
        search: &Search,
        skip: usize,
    ) -> Answer<Vec<Found>> {
        let has = |loader: &Loader| targets.iter().any(|game| game.loaders.contains(loader));
        let loaders = [Loader::NeoForge, Loader::Fabric].into_iter().filter(has);
        let loaders: Vec<_> = loaders
            .filter(|loader| search.loader.is_none_or(|chosen| chosen == *loader))
            .collect();
        let minecraft: Vec<_> = targets.into_iter().map(|game| game.minecraft).collect();
        if loaders.is_empty() || minecraft.is_empty() {
            return Ok(Vec::new());
        }
        let games = Games {
            minecraft: &minecraft,
            loaders: &loaders,
        };
        let found = self
            .market
            .search(search.site, kind, &search.query, games, skip);
        Ok(found.map_err(fail)?.into_iter().map(offer).collect())
    }

    /// The games that kubers can run modpacks with, the best first, or just the
    /// one of this version.
    fn games(&self, minecraft: Option<&str>) -> Answer<Vec<Target>> {
        if self.versions.get().is_none() {
            // Whoever is first is as good as any other.
            let _ = self.versions.set(self.versions()?);
        }
        let versions = self.versions.get().into_iter().flatten().cloned();
        let wanted = versions.filter(|version| {
            version.is_finished && minecraft.is_none_or(|wanted| wanted == version.minecraft)
        });
        let games = wanted.filter_map(|version| {
            let loaders = match version.help {
                Help::LoadsAll | Help::LoadsEither => vec![Loader::NeoForge, Loader::Fabric],
                Help::LoadsFabric => vec![Loader::Fabric],
                Help::Assists(_) | Help::Nothing => return None,
            };
            Some(Target {
                minecraft: version.minecraft,
                loaders,
            })
        });
        Ok(games.collect())
    }

    /// Makes an instance out of a modpack, with all that it wants. Gives its
    /// folder, and what the player has to download by hand.
    pub(super) fn make_from(
        &self,
        pack: &Found,
        minecraft: Option<&str>,
        job: &Job,
    ) -> Answer<(PathBuf, Vec<ByHand>)> {
        job.enter(Stage::Mods);
        let games = self.games(minecraft)?;
        let file = match self.market.pack(pack.site, &pack.id, &games) {
            Err(kubers_market::MarketError::NoFile(name)) => return Err(Failure::NoPack(name)),
            file => file.map_err(fail)?,
        };
        let Some(url) = file.url else {
            return Err(Failure::OnlyOnSite(file.name));
        };
        fs::create_dir_all(&self.folder).map_err(fail)?;
        let new = tempfile::tempdir_in(&self.folder).map_err(fail)?;
        let path = new.path().join("pack.zip");
        let download = Download {
            url,
            path: path.clone(),
            sha1: file.sha1,
            size: Some(file.size),
        };
        self.net
            .fetch(vec![download], &job.progress)
            .map_err(fail)?;

        let mut opened = Pack::open(&path).map_err(fail)?;
        let minecraft = opened.minecraft().to_owned();
        let runs = |loader| match help(&minecraft) {
            Help::LoadsAll | Help::LoadsEither => {
                matches!(loader, Loader::NeoForge | Loader::Fabric)
            }
            Help::LoadsFabric => loader == Loader::Fabric,
            Help::Assists(_) | Help::Nothing => false,
        };
        // The site may have been told something else.
        if !opened.loader().is_none_or(runs) || help(&minecraft) == Help::Nothing {
            return Err(Failure::NoPack(pack.name.clone()));
        }
        let (files, mut by_hand) = self.wanted(opened.files())?;
        let mods = files.len();
        let made = self.library.build(&pack.name, &minecraft, |game| {
            let files = files.into_iter().map(|file| Download {
                path: game.join(&file.path),
                ..file
            });
            self.net.fetch(files.collect(), &job.progress)?;
            opened.unpack(game)?;
            fs::create_dir_all(game.join("mods"))?;
            if job.progress.is_cancelled() {
                return Err(kubers_net::NetError::Cancelled.into());
            }
            Ok::<_, anyhow::Error>(())
        });
        let mut made = made.map_err(fail)?;
        if mods >= MANY {
            made.about.memory = made.about.memory.max(MORE_MEMORY);
        }
        // Its mods were chosen to go together.
        made.about.is_locked = true;
        made.save().map_err(fail)?;
        for file in &mut by_hand {
            file.path = made.game().join(&file.path);
        }
        Ok((made.folder, by_hand))
    }

    /// The files that a modpack wants, with their paths in the game's folder,
    /// and those that only the player can get. What it can do without is there
    /// but turned off, for the player to choose.
    fn wanted(&self, files: &Files) -> Answer<(Vec<Download>, Vec<ByHand>)> {
        let numbered = match files {
            Files::Listed(files) => {
                let files = files.iter().map(|file| Download {
                    url: file.url.clone(),
                    path: place(&file.path, file.is_optional),
                    sha1: Some(file.sha1.clone()),
                    size: file.size,
                });
                return Ok((files.collect(), Vec::new()));
            }
            Files::Numbered(numbered) => numbered,
        };
        let ids: Vec<_> = numbered.iter().map(|file| file.id).collect();
        let listed = self.market.listed(&ids).map_err(fail)?;
        let mut downloads = Vec::new();
        let mut by_hand = Vec::new();
        for each in listed {
            let optional = numbered
                .iter()
                .any(|file| file.id == each.id && file.is_optional);
            let ModFile {
                name,
                file,
                url,
                sha1,
                size,
                page,
                ..
            } = each.file;
            let path = place(&Path::new(each.folder).join(file), optional);
            match url {
                Some(url) => downloads.push(Download {
                    url,
                    path,
                    sha1,
                    size: Some(size),
                }),
                None => by_hand.push(ByHand {
                    name,
                    page,
                    path,
                    sha1,
                    size,
                }),
            }
        }
        Ok((downloads, by_hand))
    }
}

fn place(path: &Path, is_off: bool) -> PathBuf {
    let mut path = path.as_os_str().to_owned();
    if is_off {
        path.push(OFF);
    }
    path.into()
}
