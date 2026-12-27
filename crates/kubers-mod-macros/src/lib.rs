//! The part of `kubers-mod` that runs while a mod is compiled.

use std::fmt::Write;
use std::path::Path;
use std::{env, fs};

use proc_macro::TokenStream;
use toml::{Table, Value};

/// Gives what the mod's `mod.toml` adds a constant each: a block `lamp` is
/// `blocks::LAMP`, an item `wrench` is `items::WRENCH`, and the look `lit` of
/// the block is `blocks::lamp::LIT`. A creature `imp` is `mobs::IMP`. What a block holds and shows goes by what it
/// is: `blocks::lamp::slots::OIL`, `buttons::DIM`, and so on. So one that is not there does not compile,
/// and the editor knows them all.
///
/// Goes in the crate's root, once.
#[proc_macro]
pub fn names(_: TokenStream) -> TokenStream {
    let code = match env::var("CARGO_MANIFEST_DIR") {
        Ok(folder) => write(&Path::new(&folder).join("mod.toml")),
        Err(_) => Err("only Cargo tells where the mod's mod.toml is".to_owned()),
    };
    let code = code.unwrap_or_else(|error| format!("::core::compile_error!({error:?});"));
    code.parse().unwrap_or_default()
}

fn write(path: &Path) -> Result<String, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let mut code = constants(&text).map_err(|error| format!("mod.toml is wrong: {error}"))?;
    // Has the compiler look again when the file changes.
    let path = path.to_string_lossy();
    let _ = write!(code, "const _: &str = ::core::include_str!({path:?});");
    Ok(code)
}

fn constants(manifest: &str) -> Result<String, String> {
    let manifest: Table = manifest
        .parse()
        .map_err(|error: toml::de::Error| error.to_string())?;
    let id = manifest
        .get("id")
        .and_then(Value::as_str)
        .ok_or("it has no id")?;
    let mut code = String::new();
    for (section, kind) in [
        ("blocks", "Block"),
        ("items", "Item"),
        ("screens", "Screen"),
        ("mobs", "MobKind"),
        ("fluids", "Fluid"),
        ("hooks", "Hook"),
    ] {
        let mut constants = String::new();
        for (name, about) in manifest
            .get(section)
            .and_then(Value::as_table)
            .into_iter()
            .flatten()
        {
            check(name)?;
            let shown = about.get("name").or_else(|| about.get("title"));
            let shown = shown.and_then(in_english).unwrap_or(name);
            let constant = name.to_ascii_uppercase();
            // Nobody but the mod has to do with its screens and hooks.
            let full = match section {
                "screens" | "hooks" => name.clone(),
                _ => format!("{id}:{name}"),
            };
            let _ = write!(
                constants,
                "#[doc = {shown:?}] pub const {constant}: ::kubers_mod::{kind} = \
                 ::kubers_mod::{kind}::named({full:?});"
            );
            let parts = parts(id, name, about)?;
            if !parts.is_empty() {
                let _ = write!(
                    constants,
                    "/// What is on it.\npub mod r#{name} {{ {parts} }}"
                );
            }
        }
        let _ = write!(
            code,
            "/// The mod's own {section}, from its `mod.toml`.\n\
             #[allow(dead_code)] pub mod {section} {{ {constants} }}\n"
        );
    }
    Ok(code)
}

/// What players call something, in English when it has several names.
fn in_english(name: &Value) -> Option<&str> {
    match name {
        Value::Table(names) => names.get("en_us").or_else(|| names.values().next()),
        name => Some(name),
    }
    .and_then(Value::as_str)
}

/// The constants for what a block or a screen has: its looks right there, and
/// all else by what it is, such as `buttons::START`.
fn parts(id: &str, owner: &str, about: &Value) -> Result<String, String> {
    let names = |section: Option<&Value>| -> Vec<String> {
        let section = section.and_then(Value::as_table).into_iter().flatten();
        section.map(|(name, _)| name.clone()).collect()
    };
    // A screen of its own has right there what a block's has in `screen`.
    let on_screen = |section: &str| {
        let inside = about.get("screen").and_then(|screen| screen.get(section));
        names(inside.or_else(|| about.get(section)))
    };
    let constants = |kind: &str, names: Vec<String>, before: &str| {
        let mut code = String::new();
        for name in names {
            check(&name)?;
            let constant = name.to_ascii_uppercase();
            let full = format!("{before}{name}");
            let _ = write!(
                code,
                "#[doc = {name:?}] pub const {constant}: ::kubers_mod::{kind} = \
                 ::kubers_mod::{kind}::named({full:?});"
            );
        }
        Ok::<_, String>(code)
    };
    let mut code = constants("Look", names(about.get("looks")), "")?;
    for (section, kind, names, before) in [
        ("slots", "Slots", names(about.get("slots")), String::new()),
        ("tanks", "Tank", names(about.get("tanks")), String::new()),
        ("bars", "Bar", on_screen("bars"), String::new()),
        ("texts", "Text", on_screen("texts"), String::new()),
        (
            "buttons",
            "Button",
            on_screen("buttons"),
            format!("{id}:{owner}/"),
        ),
    ] {
        let constants = constants(kind, names, &before)?;
        if !constants.is_empty() {
            let _ = write!(
                code,
                "/// Its {section}.\npub mod {section} {{ {constants} }}"
            );
        }
    }
    Ok(code)
}

fn check(name: &str) -> Result<(), String> {
    let is_name = name.starts_with(|first: char| first.is_ascii_lowercase())
        && name
            .chars()
            .all(|each| each.is_ascii_lowercase() || each.is_ascii_digit() || each == '_');
    is_name.then_some(()).ok_or_else(|| {
        format!(
            "\"{name}\" cannot be an id: it takes small letters, digits and _, \
             starting with a letter"
        )
    })
}

#[cfg(test)]
mod tests {
    use super::constants;

    #[test]
    fn what_a_mod_adds_gets_constants() {
        let code = constants(
            "id = \"lamps\"\n[blocks.big_lamp]\nname = { pt_br = \"L\", en_us = \"Big \\\"Lamp\\\"\" }\n\
             [blocks.big_lamp.looks.lit]\n[blocks.big_lamp.screen.buttons]\ndim = { at = [8, 8] }\n\
             [items.wrench]\nname = \"Wrench\"\n\
             [mobs.imp]\nname = \"Imp\"\n\
             [fluids.oil]\nname = \"Oil\"\n[blocks.big_lamp.tanks]\nfuel = { at = [8, 8], holds = 1000 }\n\
             [screens.shop]\ntitle = \"Shop\"\ntexts.money = { at = [8, 8] }",
        )
        .expect("it is right");
        for part in [
            r#"#[doc = "Big \"Lamp\""] pub const BIG_LAMP: ::kubers_mod::Block"#,
            r#"Block::named("lamps:big_lamp")"#,
            "pub mod r#big_lamp {",
            r#"LIT: ::kubers_mod::Look = ::kubers_mod::Look::named("lit")"#,
            r#"Item::named("lamps:wrench")"#,
            r#"IMP: ::kubers_mod::MobKind = ::kubers_mod::MobKind::named("lamps:imp")"#,
            r#"OIL: ::kubers_mod::Fluid = ::kubers_mod::Fluid::named("lamps:oil")"#,
            r#"FUEL: ::kubers_mod::Tank = ::kubers_mod::Tank::named("fuel")"#,
            r#"DIM: ::kubers_mod::Button = ::kubers_mod::Button::named("lamps:big_lamp/dim")"#,
            r#"#[doc = "Shop"] pub const SHOP: ::kubers_mod::Screen = ::kubers_mod::Screen::named("shop")"#,
            r#"MONEY: ::kubers_mod::Text = ::kubers_mod::Text::named("money")"#,
        ] {
            assert!(code.contains(part), "{code}");
        }
    }

    #[test]
    fn what_cannot_be_a_constant_is_named() {
        let error = constants("id = \"lamps\"\n[blocks.big-lamp]").expect_err("it has a dash");
        assert!(error.contains("big-lamp"), "{error}");
    }
}
