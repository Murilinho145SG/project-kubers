//! Compiles what shows the loading screen, which runs inside the game and so
//! has to be Java, and packs it with its pictures into the jars that the
//! crate carries.

use std::path::{Path, PathBuf};
use std::{env, fs};

use kubers_java::{
    Compiler, Jar, Result, classes_folder, files_in, files_under, game_outlines, vendored,
};

/// Where `NeoForge` looks for what its window shows.
const THEME: &str = "net/neoforged/fml/earlydisplay/theme";

fn main() -> Result<()> {
    for sources in ["java", "door", "game", "theme"] {
        println!("cargo::rerun-if-changed={sources}");
    }
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let compile = |sources: &str, class_path: &[PathBuf]| -> Result<PathBuf> {
        let classes = classes_folder(&out, sources)?;
        let compiler = Compiler {
            release: "21",
            class_path,
            strict: true,
        };
        compiler.compile(&files_under(Path::new(sources), "java")?, &classes)?;
        Ok(classes)
    };

    let door = compile("door", &[])?;
    let mut jar = Jar::create(&out.join("door.jar"))?;
    jar.add_classes(&door, &files_under(&door, "class")?)?;
    jar.finish()?;

    let asm = ["asm-9.11.jar", "asm-commons-9.11.jar", "asm-tree-9.11.jar"].map(vendored);
    let agent = compile("java", &[&asm[..], &[door]].concat())?;
    let game = compile("game", &[game_outlines(&out)?])?;
    let mut jar = Jar::create(&out.join("screen.jar"))?;
    let manifest = format!(
        "Manifest-Version: 1.0\nPremain-Class: kubers.screen.Agent\nImplementation-Version: {}\n",
        env!("CARGO_PKG_VERSION")
    );
    jar.add("META-INF/MANIFEST.MF", manifest.as_bytes())?;
    jar.add_classes(&agent, &files_under(&agent, "class")?)?;
    for class in files_under(&game, "class")? {
        // Not under their own names: Java must never find them by itself.
        let name = class.file_stem().unwrap_or_default().to_string_lossy();
        jar.add(&format!("kubers/screen/game/{name}"), &fs::read(&class)?)?;
    }
    add_theme(&mut jar)?;
    jar.finish()
}

fn add_theme(jar: &mut Jar) -> Result<()> {
    let theme = fs::read_to_string("theme/theme-default.json")?;
    let theme = theme.replace("${kubers}", env!("CARGO_PKG_VERSION"));
    jar.add(&format!("{THEME}/theme-default.json"), theme.as_bytes())?;
    // The same for those who want it dark, and on the first of April.
    for other in ["darkmode", "april-fools", "april-fools-darkmode"] {
        let theme = br#"{ "version": 1, "extends": "default" }"#;
        jar.add(&format!("{THEME}/theme-{other}.json"), theme)?;
    }
    for image in files_in(Path::new("theme/images"), "png")? {
        let name = image.file_name().unwrap_or_default().to_string_lossy();
        jar.add(&format!("{THEME}/kubers/{name}"), &fs::read(&image)?)?;
    }
    Ok(())
}
