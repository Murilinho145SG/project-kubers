//! Making mods of kubers' own.

use std::path::absolute;
use std::process::ExitCode;

use anyhow::Context;
use kubers_instance::Instance;
use kubers_krs::{Sdk, Workshop};

use crate::arguments::{Dev, New};
use crate::{game, print};

/// Starts a mod.
pub(crate) fn create(new: &New) -> anyhow::Result<ExitCode> {
    let folder = absolute(&new.path).context("cannot tell the mod's folder")?;
    let own_copy = new
        .sdk
        .as_ref()
        .map(|path| {
            let path = path.canonicalize();
            path.context("cannot find the folder of kubers-mod")
        })
        .transpose()?;
    let sdk = match &own_copy {
        Some(path) => Sdk::Folder(path),
        None => Sdk::Repository(env!("CARGO_PKG_REPOSITORY")),
    };
    kubers_krs::create(&folder, new.from, sdk)?;
    print(&format!(
        "{} is ready; its README.md says how to go on\n",
        folder.display()
    ))?;
    Ok(ExitCode::SUCCESS)
}

/// Keeps a game up to date with a mod, until it is stopped.
pub(crate) fn develop(dev: &Dev) -> anyhow::Result<ExitCode> {
    let mods = kubers_instance::mods_folder(&dev.game);
    anyhow::ensure!(
        mods.ends_with("mods") && mods.is_dir(),
        "{} has no mods folder",
        dev.game.display()
    );
    let Instance::Vanilla { minecraft } = kubers_instance::detect(&mods)? else {
        anyhow::bail!("kubers only loads .krs mods in an instance without a mod loader");
    };
    anyhow::ensure!(
        kubers_krs::supports(&minecraft),
        "kubers cannot load .krs mods on Minecraft {minecraft}"
    );
    let own = kubers_instance::game_folder(&dev.game).join(game::OWN_FOLDER);
    let folder = absolute(&dev.path).context("cannot tell the mod's folder")?;
    let mut workshop = Workshop::new(folder, mods, &own);
    loop {
        let updated = workshop.update().map_err(anyhow::Error::from);
        if let Some(file) = game::mention(updated) {
            print(&format!("{} is up to date\n", file.display()))?;
        }
        workshop.wait_for_change();
    }
}
