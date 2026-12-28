//! The player's skins: getting them, wearing them, and having the game show
//! them.

use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::sync::PoisonError;

use kubers_launcher::{Answer, Failure, Skin};
use kubers_skins::{SkinError, Skins};

use super::{Desk, fail};
use crate::game::mention;

impl Desk {
    pub(super) fn with_skins<T>(
        &self,
        act: impl FnOnce(&mut Skins) -> Result<T, SkinError>,
    ) -> Answer<T> {
        let folder = self.skins.lock().unwrap_or_else(PoisonError::into_inner);
        let mut skins = Skins::open(&folder).map_err(fail)?;
        act(&mut skins).map_err(fail)
    }

    pub(super) fn list_skins(&self) -> Answer<Vec<Skin>> {
        self.with_skins(|skins| {
            // One whose file is gone cannot be shown, and the others can.
            let list = skins.all().filter_map(|skin| {
                Some(Skin {
                    pixels: skins.pixels(&skin.id).ok()?.into(),
                    id: skin.id.clone(),
                    name: skin.name.clone(),
                    is_slim: skin.is_slim,
                })
            });
            Ok(list.collect())
        })
    }

    pub(super) fn add_skin_files(&self, files: &[PathBuf]) -> Answer<()> {
        for file in files {
            let png = fs::read(file).map_err(fail)?;
            let name = file.file_stem().unwrap_or_default().to_string_lossy();
            let skin = self.with_skins(|skins| skins.add(&name, &png))?;
            self.wear_new(&skin.id)?;
        }
        Ok(())
    }

    pub(super) fn copy_skin_of(&self, player: &str) -> Answer<()> {
        let nobody = || Failure::NoPlayer(player.to_owned());
        if !kubers_accounts::is_name(player) {
            return Err(nobody());
        }
        let found = self.minecraft.skin_of(player).map_err(fail)?;
        let found = found.ok_or_else(nobody)?;
        let skin = self.with_skins(|skins| {
            let skin = skins.add(&found.player, &found.png)?;
            // Mojang knows better than what the picture leaves empty.
            skins.change(&skin.id, &skin.name, found.is_slim)?;
            Ok(skin)
        })?;
        self.wear_new(&skin.id)
    }

    /// As [`Desk::wear_skin`], but skins can be collected without an account.
    fn wear_new(&self, id: &str) -> Answer<()> {
        match self.wear_skin(Some(id)) {
            Err(Failure::NoAccount) => Ok(()),
            worn => worn,
        }
    }

    pub(super) fn wear_skin(&self, id: Option<&str>) -> Answer<()> {
        let used =
            self.with_accounts(|accounts| Ok(accounts.used().map(|account| account.uuid.clone())))?;
        let account = used.ok_or(Failure::NoAccount)?;
        self.with_skins(|skins| skins.wear(&account, id))
    }

    /// What Java is to be told for the game to show an account's skin. The
    /// game opens without it when that fails.
    pub(super) fn dress(&self, account: &str) -> Vec<OsString> {
        let assets = self.minecraft.assets_folder();
        let folder = self.skins.lock().unwrap_or_else(PoisonError::into_inner);
        let options = Skins::open(&folder).and_then(|skins| skins.dress(account, &assets));
        mention(options.map_err(Into::into)).unwrap_or_default()
    }
}
