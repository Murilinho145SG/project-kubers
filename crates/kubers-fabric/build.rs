//! Compiles the loader, which runs inside the game and so has to be Java,
//! and packs it with what it needs into the jar that the crate carries.

use std::path::{Path, PathBuf};
use std::{env, fs};

use kubers_java::{Compiler, Jar, Result, classes_folder, files_under, shared_sources, vendored};

/// What the loader brings along.
const LIBRARIES: [&str; 7] = [
    "asm-9.11.jar",
    "asm-analysis-9.11.jar",
    "asm-commons-9.11.jar",
    "asm-tree-9.11.jar",
    "asm-util-9.11.jar",
    "class-tweaker-0.3.0.jar",
    "sponge-mixin-0.17.5+mixin.0.8.7.jar",
];

/// What it finds in the game.
const GAME_LIBRARIES: [&str; 2] = ["gson-2.14.0.jar", "log4j-api-2.26.0.jar"];

/// Mixin looks up which ASM it has got, to know which Java it can deal with.
const MANIFEST: &[u8] = b"Manifest-Version: 1.0\nPremain-Class: kubers.fabric.Agent\n\n\
    Name: org/objectweb/asm/\nImplementation-Version: 9.11\n";

/// The classes Mixin asks for, which are how it knows where it is.
const SERVICES: [(&str, &str); 3] = [
    ("IGlobalPropertyService", "MixinProperties"),
    ("IMixinService", "MixinService"),
    ("IMixinServiceBootstrap", "MixinServiceBootstrap"),
];

fn main() -> Result<()> {
    println!("cargo::rerun-if-changed=java");
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let classes = classes_folder(&out, "classes")?;
    let libraries = LIBRARIES.map(vendored);
    let mut class_path = GAME_LIBRARIES.map(vendored).to_vec();
    class_path.extend_from_slice(&libraries);

    // Fabric's API and kubers' loader use each other, so they are compiled
    // as one first; then ours again, to be held to our own standards.
    let mut ours = files_under(Path::new("java"), "java")?;
    ours.extend(shared_sources()?);
    let mut all = files_under(&vendored("fabric-loader"), "java")?;
    all.extend_from_slice(&ours);
    for (sources, strict) in [(&all, false), (&ours, true)] {
        let compiler = Compiler {
            release: "21",
            class_path: &class_path,
            strict,
        };
        compiler.compile(sources, &classes)?;
    }

    let mut jar = Jar::create(&out.join("loader.jar"))?;
    jar.add("META-INF/MANIFEST.MF", MANIFEST)?;
    jar.add_classes(&classes, &files_under(&classes, "class")?)?;
    for library in &libraries {
        jar.add_library(library)?;
    }
    for (service, class) in SERVICES {
        jar.add(
            &format!("META-INF/services/org.spongepowered.asm.service.{service}"),
            format!("kubers.fabric.mixin.{class}\n").as_bytes(),
        )?;
    }
    for (name, license) in [
        ("fabric-loader", "fabric-loader/LICENSE"),
        ("asm", "licenses/asm.txt"),
        ("sponge-mixin", "licenses/sponge-mixin.txt"),
    ] {
        jar.add(
            &format!("META-INF/licenses/{name}.txt"),
            &fs::read(vendored(license))?,
        )?;
    }
    jar.finish()?;

    fs::copy(
        vendored("mixinextras-fabric-0.5.5.jar"),
        out.join("mixinextras.jar"),
    )?;
    Ok(())
}
