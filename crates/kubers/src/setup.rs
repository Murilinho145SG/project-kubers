//! The window that sets kubers up in a launcher.

use std::env;
use std::path::Path;

use anyhow::Context;
use kubers_core::{Help, Language};
use kubers_instance::Instance;
use kubers_setup::{Game, Setup, Version};

pub(crate) fn open(language: Language) -> anyhow::Result<()> {
    let setup = Setup {
        language,
        kubers: env::current_exe().context("cannot find kubers' own program")?,
        describe,
        versions: versions(),
    };
    Ok(kubers_setup::open(setup)?)
}

fn describe(folder: &Path) -> Option<Game> {
    let mods = kubers_instance::game_folder(folder).join("mods");
    let (minecraft, loader) = match kubers_instance::detect(folder).ok()? {
        Instance::Vanilla { minecraft } => (minecraft, None),
        Instance::Modded(game) => (game.minecraft, Some((game.loader, game.loader_version))),
    };
    let help = match &loader {
        Some((loader, _)) => Help::Assists(*loader),
        None => help(&minecraft),
    };
    Some(Game {
        minecraft,
        loader,
        help,
        mods,
    })
}

/// What kubers does for a game without a loader.
pub(crate) fn help(minecraft: &str) -> Help {
    if kubers_bridge::supports(minecraft) && kubers_krs::supports(minecraft) {
        Help::LoadsAll
    } else if kubers_neoforge::versions_for(minecraft).next().is_some() {
        Help::LoadsEither
    } else if kubers_fabric::supports(minecraft) {
        Help::LoadsFabric
    } else {
        Help::Nothing
    }
}

/// The versions that kubers has everything for come first, then the newest.
fn versions() -> Vec<Version> {
    let mut versions: Vec<Version> = kubers_neoforge::minecraft_versions()
        .map(|minecraft| Version {
            minecraft: minecraft.to_owned(),
            help: help(minecraft),
        })
        .collect();
    versions.reverse();
    versions.sort_by_key(|version| version.help != Help::LoadsAll);
    versions
}

#[cfg(test)]
mod tests {
    use kubers_core::Loader;

    use super::*;

    #[test]
    fn new_instances_load_all_kinds_of_mods_unless_told_otherwise() {
        let versions = versions();
        assert_eq!(versions[0].help, Help::LoadsAll);
        assert!(versions.iter().all(|version| version.help != Help::Nothing));
        assert_eq!(help("1.12.2"), Help::Nothing);
        assert_eq!(help("26.1"), Help::LoadsFabric);
    }

    #[test]
    fn a_loader_that_is_there_goes_on_loading_the_mods() {
        let folder = tempfile::tempdir().unwrap();
        let pack = r#"{"components":[{"uid":"net.minecraft","version":"26.1.2"},
            {"uid":"net.neoforged","version":"26.1.2.130"}]}"#;
        std::fs::write(folder.path().join("mmc-pack.json"), pack).unwrap();
        let game = describe(folder.path()).unwrap();
        assert_eq!(game.help, Help::Assists(Loader::NeoForge));
        assert_eq!(game.minecraft, "26.1.2");
    }
}
