//! Tells what a class belongs to when no mod installed holds it.

use kubers_core::{Loader, Platform};

/// Libraries mods often use without declaring, by where their classes are.
const KNOWN: [(&str, &str); 22] = [
    ("com.github.alexthe666.citadel", "Citadel"),
    (
        "com.teamresourceful.resourcefulconfig",
        "Resourceful Config",
    ),
    ("com.teamresourceful.resourcefullib", "Resourceful Lib"),
    ("com.terraformersmc.modmenu", "Mod Menu"),
    ("dev.architectury", "Architectury API"),
    ("dev.emi.emi", "EMI"),
    ("dev.emi.trinkets", "Trinkets"),
    ("dev.isxander.yacl3", "YetAnotherConfigLib"),
    ("dev.latvian.mods.kubejs", "KubeJS"),
    ("io.wispforest.owo", "oωo"),
    ("kotlin", "Kotlin for Forge"),
    ("me.shedaniel.autoconfig", "Cloth Config API"),
    ("me.shedaniel.clothconfig2", "Cloth Config API"),
    ("mezz.jei", "Just Enough Items"),
    ("net.caffeinemc.mods.sodium", "Sodium"),
    ("net.fabricmc.fabric", "Fabric API"),
    ("net.irisshaders.iris", "Iris"),
    ("snownee.jade", "Jade"),
    ("software.bernie.geckolib", "GeckoLib"),
    ("terrablender", "TerraBlender"),
    ("top.theillusivec4.curios", "Curios API"),
    ("vazkii.patchouli", "Patchouli"),
];

fn is_in(class: &str, package: &str) -> bool {
    class
        .strip_prefix(package)
        .is_some_and(|rest| rest.starts_with('.'))
}

/// Whether a class of the game is one that servers do not have.
pub(crate) fn is_client_only(class: &str) -> bool {
    is_in(class, "net.minecraft.client") || is_in(class, "com.mojang.blaze3d")
}

/// The part of the game a class belongs to.
pub(crate) fn platform(class: &str) -> Option<Platform> {
    const PLATFORMS: [(&str, Platform); 5] = [
        ("net.minecraft", Platform::Minecraft),
        ("com.mojang", Platform::Minecraft),
        ("net.neoforged", Platform::Loader(Loader::NeoForge)),
        ("net.minecraftforge", Platform::Loader(Loader::Forge)),
        ("net.fabricmc.loader", Platform::Loader(Loader::Fabric)),
    ];
    PLATFORMS
        .iter()
        .find(|(package, _)| is_in(class, package))
        .map(|(_, platform)| *platform)
}

/// The well-known library a class belongs to.
pub(crate) fn known(class: &str) -> Option<&'static str> {
    KNOWN
        .iter()
        .find(|(package, _)| is_in(class, package))
        .map(|(_, name)| *name)
}
