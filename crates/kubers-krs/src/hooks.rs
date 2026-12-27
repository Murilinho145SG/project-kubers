//! Hooks in methods of the game and of mods written in Java, for all that kubers
//! has no way of its own to do.

use std::collections::BTreeMap;
use std::fmt::Write;

use serde::Deserialize;

use crate::manifest::{Manifest, is_id};

/// Where a mod wants to be asked.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Hook {
    /// With its package, and a `$` before a class that is within another.
    pub(crate) class: String,
    method: String,
    /// What it takes, by the short names of the classes, to tell it from others of
    /// the same name.
    takes: Option<Vec<String>>,
    #[serde(default)]
    at: At,
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum At {
    /// Before anything of it is done.
    #[default]
    Start,
    /// When it is done.
    End,
}

fn is_name(text: &str) -> bool {
    !text.is_empty()
        && !text.starts_with(|first: char| first.is_ascii_digit())
        && text
            .chars()
            .all(|each| each.is_ascii_alphanumeric() || "_$".contains(each))
}

impl Hook {
    fn check(&self) -> Result<(), String> {
        let class = &self.class;
        if !class.contains('.') || !class.split('.').all(is_name) {
            return Err(format!(
                "\"{class}\" is no class: they are called like \
                 \"net.minecraft.world.level.block.CactusBlock\""
            ));
        }
        let of_java = ["java.", "javax.", "jdk.", "sun.", "kubers."];
        if of_java.iter().any(|of| class.starts_with(of)) {
            return Err(format!("\"{class}\" is neither the game's nor a mod's"));
        }
        if !is_name(&self.method) {
            return Err(format!(
                "\"{}\" is no method that can have a hook",
                self.method
            ));
        }
        let is_type = |name: &String| is_name(name.trim_end_matches("[]"));
        match self.takes.iter().flatten().find(|name| !is_type(name)) {
            Some(name) => Err(format!("\"{name}\" is no short name of a class")),
            None => Ok(()),
        }
    }
}

pub(crate) fn check(manifest: &Manifest) -> Result<(), String> {
    manifest.hooks.iter().try_for_each(|(name, hook)| {
        if !is_id(name) {
            return Err(format!("a hook cannot be called \"{name}\""));
        }
        hook.check()
            .map_err(|error| format!("the hook in \"{}\": {error}", hook.method))
    })
}

/// Writes down the hooks of a mod for the part that edits the classes, each in a
/// line: `HookEdits.java` reads it.
pub(crate) fn plan(mod_id: &str, hooks: &BTreeMap<String, Hook>) -> String {
    let mut plan = String::new();
    for (name, hook) in hooks {
        let at = match hook.at {
            At::Start => "start",
            At::End => "end",
        };
        // Taking nothing is not the same as not saying it.
        let takes = hook.takes.as_ref();
        let takes = takes.map_or_else(|| "?".to_owned(), |takes| takes.join(","));
        let _ = writeln!(
            plan,
            "{mod_id}:{name}\t{}\t{}\t{at}\t{takes}",
            hook.class, hook.method
        );
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::plan;
    use crate::manifest;

    const CACTI: &str = r#"
        id = "cacti"
        name = "Cacti"
        version = "1"
        [hooks.grows]
        class = "net.minecraft.world.level.block.CactusBlock"
        method = "randomTick"
        [hooks.slides]
        class = "net.minecraft.world.level.block.Block"
        method = "getFriction"
        takes = []
        at = "end"
    "#;

    #[test]
    fn hooks_are_written_down_in_lines() {
        let manifest = manifest::parse_toml(CACTI).expect("it is right");
        let plan = plan(&manifest.id, &manifest.hooks);
        assert_eq!(
            plan,
            "cacti:grows\tnet.minecraft.world.level.block.CactusBlock\trandomTick\tstart\t?\n\
             cacti:slides\tnet.minecraft.world.level.block.Block\tgetFriction\tend\t\n"
        );
    }

    #[test]
    fn what_can_have_no_hook_is_said() {
        for (wrong, by, what) in [
            (
                "net.minecraft.world.level.block.Block",
                "Block",
                "CactusBlock",
            ),
            (
                "net.minecraft.world.level.block.Block",
                "java.lang.String",
                "neither",
            ),
            ("getFriction", "<init>", "<init>"),
            ("takes = []", "takes = [\"a.b\"]", "a.b"),
        ] {
            let wrong = format!("\"{wrong}\"").replace("\"takes = []\"", "takes = []");
            let by = if by.starts_with("takes") {
                by.to_owned()
            } else {
                format!("\"{by}\"")
            };
            let error = manifest::parse_toml(&CACTI.replacen(&wrong, &by, 1)).expect_err(what);
            assert!(error.contains(what), "{error}");
        }
    }
}
