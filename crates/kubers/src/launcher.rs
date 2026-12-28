//! kubers' own launcher: hands what its window asks for to the features that
//! do it.

mod by_hand;
mod failures;
mod mods;
mod packs;
mod play;
mod skins;
mod update;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::{env, fs};

use anyhow::Context;
use kubers_accounts::Accounts;
use kubers_core::{Help, Language, Loader, Site};
use kubers_files::data_folder;
use kubers_launcher::{
    About, Account, Answer, Backend, ByHand, Found, Instance, Job, ModFile, Newer, Other, Picture,
    Search, Skin, Version,
};
use kubers_library::Library;
use kubers_market::{Market, Project};
use kubers_minecraft::Minecraft;
use kubers_net::Net;
use kubers_update::Updates;

use self::failures::fail;
use self::update::Update;
use crate::setup::help;

/// Where `CurseForge`'s key is, below the folder for settings. Copies of
/// kubers that are given out have it built in instead.
const KEY: &str = "kubers/curseforge.key";

struct Desk {
    language: Language,
    /// Where all of it is.
    folder: PathBuf,
    kubers: PathBuf,
    /// Whoever holds the file's path may change it.
    accounts: Mutex<PathBuf>,
    /// The same, for the folder of the skins.
    skins: Mutex<PathBuf>,
    library: Library,
    minecraft: Minecraft,
    market: Market,
    net: Net,
    /// What Mojang said, for looking for modpacks asks for it again and again.
    versions: OnceLock<Vec<Version>>,
    update: Update,
}

pub(crate) fn open(language: Language) -> anyhow::Result<()> {
    let folder = data_folder().context("the system does not say where to keep things")?;
    let folder = folder.join("kubers");
    let net = Net::default();
    let running = env::current_exe().context("cannot find kubers' own program")?;
    let updates = Updates::new(net.clone(), &running, folder.join("updates"));
    let desk = Arc::new(Desk {
        language,
        folder: folder.clone(),
        // Looked up only now, for a new version may take the file's place.
        kubers: kubers_update::program(running),
        accounts: Mutex::new(folder.join("accounts.json")),
        skins: Mutex::new(folder.join("skins")),
        library: Library::new(folder.join("instances")),
        minecraft: Minecraft::new(folder.clone(), net.clone()),
        market: Market::new(net.clone(), curseforge_key()),
        net,
        versions: OnceLock::new(),
        update: Update::new(updates),
    });
    kubers_launcher::open(language, &folder, desk.clone())?;
    if let Some(next) = desk.update.next() {
        next.take_over().context("cannot start the new version")?;
    }
    Ok(())
}

fn curseforge_key() -> Option<String> {
    let set = env::var_os("XDG_CONFIG_HOME").filter(|path| !path.is_empty());
    let settings = set
        .map(PathBuf::from)
        .or_else(|| Some(env::home_dir()?.join(".config")));
    let own = settings.and_then(|settings| fs::read_to_string(settings.join(KEY)).ok());
    let own = own.map(|key| key.trim().to_owned());
    own.filter(|key| !key.is_empty())
        .or_else(|| option_env!("KUBERS_CURSEFORGE_KEY").map(str::to_owned))
        .filter(|key| !key.is_empty())
}

impl Desk {
    fn with_accounts<T>(
        &self,
        act: impl FnOnce(&mut Accounts) -> Result<T, kubers_accounts::AccountError>,
    ) -> Answer<T> {
        let path = self.accounts.lock().unwrap_or_else(PoisonError::into_inner);
        let mut accounts = Accounts::open(&path).map_err(fail)?;
        act(&mut accounts).map_err(fail)
    }

    fn read_page(&self, site: Site, id: &str) -> Answer<About> {
        let about = self.market.about(site, id).map_err(fail)?;
        Ok(About {
            found: offer(about.project),
            minecraft: about.minecraft,
            text: about.text,
        })
    }

    /// Gives the page of the mod that a file is of.
    fn find_page(&self, file: &Path) -> Answer<Option<About>> {
        let bytes = fs::read(file).map_err(fail)?;
        let known = self.market.identify(&bytes).map_err(fail)?;
        known
            .map(|(site, id)| self.read_page(site, &id))
            .transpose()
    }
}

impl Backend for Desk {
    fn accounts(&self) -> Answer<Vec<Account>> {
        let mut accounts: Vec<Account> = self.with_accounts(|accounts| {
            let used = accounts.used().map(|account| account.uuid.clone());
            let all = accounts.all().iter().map(|account| Account {
                id: account.uuid.clone(),
                name: account.name.clone(),
                is_used: used.as_ref() == Some(&account.uuid),
                skin: None,
            });
            Ok(all.collect())
        })?;
        self.with_skins(|skins| {
            for account in &mut accounts {
                account.skin = skins.worn(&account.id).map(|skin| skin.id.clone());
            }
            Ok(accounts)
        })
    }

    fn newer(&self) -> Answer<Option<Newer>> {
        self.update.newer()
    }

    fn fetch_newer(&self, job: &Job) -> Answer<()> {
        self.update.fetch(job)
    }

    fn install_newer(&self) -> Answer<()> {
        self.update.install()
    }

    fn skins(&self) -> Answer<Vec<Skin>> {
        self.list_skins()
    }

    fn add_skins(&self, files: &[PathBuf]) -> Answer<()> {
        self.add_skin_files(files)
    }

    fn add_skin_of(&self, player: &str) -> Answer<()> {
        self.copy_skin_of(player)
    }

    fn change_skin(&self, id: &str, name: &str, is_slim: bool) -> Answer<()> {
        self.with_skins(|skins| skins.change(id, name, is_slim))
    }

    fn remove_skin(&self, id: &str) -> Answer<()> {
        self.with_skins(|skins| skins.remove(id))
    }

    fn wear(&self, id: Option<&str>) -> Answer<()> {
        self.wear_skin(id)
    }

    fn add_account(&self, name: &str) -> Answer<()> {
        let account = kubers_accounts::Account::offline(name).map_err(fail)?;
        self.with_accounts(|accounts| accounts.add(account))
    }

    fn use_account(&self, id: &str) -> Answer<()> {
        self.with_accounts(|accounts| accounts.choose(id))
    }

    fn remove_account(&self, id: &str) -> Answer<()> {
        self.with_accounts(|accounts| accounts.remove(id))
    }

    fn instances(&self) -> Answer<Vec<Instance>> {
        let list = self.library.list().map_err(fail)?;
        Ok(list.into_iter().map(describe).collect())
    }

    fn versions(&self) -> Answer<Vec<Version>> {
        let releases = self.minecraft.releases().map_err(fail)?;
        let mut versions: Vec<Version> = releases
            .into_iter()
            .map(|release| Version {
                help: help(&release.id),
                minecraft: release.id,
                is_finished: release.is_finished,
            })
            .collect();
        versions.sort_by_key(|version| match version.help {
            Help::LoadsAll => 0,
            Help::Nothing => 2,
            _ => 1,
        });
        Ok(versions)
    }

    fn create(&self, name: &str, minecraft: &str) -> Answer<()> {
        self.library.create(name, minecraft).map_err(fail)?;
        Ok(())
    }

    fn others(&self) -> Answer<Vec<Other>> {
        let found = kubers_setup::find_instances().into_iter();
        // One that has a loader kubers does not know could not be played.
        let others = found.filter_map(|found| {
            let minecraft = match kubers_instance::detect(&found.folder).ok()? {
                kubers_instance::Instance::Vanilla { minecraft } => minecraft,
                kubers_instance::Instance::Modded(game) => game.minecraft,
            };
            Some(Other {
                launcher: found.launcher.to_owned(),
                name: found.name,
                game: found.game,
                help: help(&minecraft),
                minecraft,
            })
        });
        Ok(others.collect())
    }

    fn bring(&self, other: &Other) -> Answer<()> {
        let (name, minecraft) = (&other.name, &other.minecraft);
        let copy = self.library.copy(&other.game, name, minecraft);
        copy.map_err(fail)?;
        Ok(())
    }

    fn change(&self, folder: &Path, name: &str, memory: u32) -> Answer<()> {
        let mut instance = self.library.open(folder).map_err(fail)?;
        name.clone_into(&mut instance.about.name);
        instance.about.memory = memory;
        instance.save().map_err(fail)
    }

    fn lock(&self, folder: &Path, is_locked: bool) -> Answer<()> {
        let mut instance = self.library.open(folder).map_err(fail)?;
        instance.about.is_locked = is_locked;
        instance.save().map_err(fail)
    }

    fn duplicate(&self, folder: &Path, name: &str) -> Answer<()> {
        let instance = self.library.open(folder).map_err(fail)?;
        self.library.duplicate(&instance, name).map_err(fail)?;
        Ok(())
    }

    fn remove(&self, folder: &Path) -> Answer<()> {
        self.library.remove(folder).map_err(fail)
    }

    fn mods(&self, folder: &Path) -> Answer<Vec<ModFile>> {
        self.list_mods(folder)
    }

    fn switch_mod(&self, folder: &Path, file: &str, is_on: bool) -> Answer<()> {
        let instance = self.unlocked(folder)?;
        instance.switch_mod(file, is_on).map_err(fail)
    }

    fn remove_mod(&self, folder: &Path, file: &str) -> Answer<()> {
        let instance = self.unlocked(folder)?;
        instance.remove_mod(file).map_err(fail)
    }

    fn problems(&self, folder: &Path) -> Answer<Option<String>> {
        self.check(folder)
    }

    fn play(&self, folder: &Path, job: &Job) -> Answer<Option<String>> {
        self.run(folder, job)
    }

    fn popular(&self) -> Answer<Vec<Found>> {
        self.find_popular()
    }

    fn search(&self, search: &Search, skip: usize) -> Answer<Vec<Found>> {
        self.find(search, skip)
    }

    fn installed(&self, folder: &Path, site: Site) -> Answer<Vec<String>> {
        let instance = self.library.open(folder).map_err(fail)?;
        let mods = instance.mods().map_err(fail)?;
        let files: Vec<_> = mods.into_iter().map(|each| each.path).collect();
        self.market.recognize(site, &files).map_err(fail)
    }

    fn about(&self, site: Site, id: &str) -> Answer<About> {
        self.read_page(site, id)
    }

    fn about_file(&self, file: &Path) -> Answer<Option<About>> {
        self.find_page(file)
    }

    fn install(&self, folder: &Path, site: Site, id: &str, job: &Job) -> Answer<Vec<ByHand>> {
        self.install_mod(folder, site, id, job)
    }

    fn install_pack(
        &self,
        pack: &Found,
        minecraft: Option<&str>,
        job: &Job,
    ) -> Answer<(PathBuf, Vec<ByHand>)> {
        self.make_from(pack, minecraft, job)
    }

    fn take_in(&self, folder: &Path, files: &[ByHand]) -> Answer<Vec<bool>> {
        self.take_downloads(folder, files)
    }

    fn picture(&self, picture: &Picture) -> Option<Vec<u8>> {
        match picture {
            Picture::Online(url) | Picture::Large(url) => self.net.bytes(url, &[]).ok(),
            Picture::Mod(jar) => {
                // Without an icon of its own, players know it by the site's.
                let online = || {
                    let about = self.find_page(jar).ok()??;
                    self.net.bytes(&about.found.icon?, &[]).ok()
                };
                let own = kubers_jars::icon(jar);
                own.or_else(online).or_else(|| kubers_jars::logo(jar))
            }
            Picture::Taken(game) => {
                let taken = fs::read_dir(game.join("screenshots")).ok()?;
                let taken = taken.filter_map(|entry| Some(entry.ok()?.path()));
                // The game names them after the time they were taken.
                let last = taken.filter(|path| path.extension().is_some_and(|end| end == "png"));
                fs::read(last.max()?).ok()
            }
        }
    }
}

fn offer(project: Project) -> Found {
    Found {
        site: project.site,
        kind: project.kind,
        downloads: project.downloads,
        id: project.id,
        name: project.name,
        author: project.author,
        about: project.about,
        page: project.page,
        icon: project.icon,
        loaders: project.loaders,
    }
}

fn describe(instance: kubers_library::Instance) -> Instance {
    let mods = instance.mods().unwrap_or_default();
    let game = instance.game();
    let mut loaders = Vec::new();
    if mods.iter().any(|each| each.is_on) {
        let needed = kubers_jars::needed_loaders(&game.join("mods"));
        // Without them the window only tells less.
        loaders.extend(needed.unwrap_or_default().iter().map(Loader::to_string));
        if mods.iter().any(|each| each.is_on && is_own(&each.name)) {
            loaders.push("kubers".into());
        }
    }
    let about = instance.about;
    Instance {
        game,
        loaders,
        help: help(&about.minecraft),
        minecraft: about.minecraft,
        mods: mods.iter().filter(|each| each.is_on).count(),
        name: about.name,
        memory: about.memory,
        played: about.played / 60,
        is_locked: about.is_locked,
        folder: instance.folder,
    }
}

/// Whether a file is a mod made for kubers.
fn is_own(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|kind| kind == "krs")
}
