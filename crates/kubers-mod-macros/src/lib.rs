//! The part of `kubers-mod` that runs while a mod is compiled.

use std::fmt::Write;
use std::path::Path;
use std::{env, fs};

use proc_macro::TokenStream;
use toml::{Table, Value};

/// Gives what the mod's `mod.toml` adds a constant each: a block `lamp` is
/// `blocks::LAMP`, an item `wrench` is `items::WRENCH`, and the look `lit` of
/// the block is `blocks::lamp::LIT`. So one that is not there does not compile,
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
    for (section, kind) in [("blocks", "Block"), ("items", "Item")] {
        let mut constants = String::new();
        for (name, about) in manifest
            .get(section)
            .and_then(Value::as_table)
            .into_iter()
            .flatten()
        {
            check(name)?;
            let shown = match about.get("name") {
                Some(Value::Table(names)) => names.get("en_us").or_else(|| names.values().next()),
                name => name,
            };
            let shown = shown.and_then(Value::as_str).unwrap_or(name);
            let constant = name.to_ascii_uppercase();
            let full = format!("{id}:{name}");
            let _ = write!(
                constants,
                "#[doc = {shown:?}] pub const {constant}: ::kubers_mod::{kind} = \
                 ::kubers_mod::{kind}::named({full:?});"
            );
            let looks = about.get("looks").and_then(Value::as_table);
            if let Some(looks) = looks.filter(|_| section == "blocks") {
                let _ = write!(constants, "/// How it can look.\npub mod r#{name} {{");
                for look in looks.keys() {
                    check(look)?;
                    let constant = look.to_ascii_uppercase();
                    let _ = write!(
                        constants,
                        "#[doc = {look:?}] pub const {constant}: ::kubers_mod::Look = \
                         ::kubers_mod::Look::named({look:?});"
                    );
                }
                constants.push('}');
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
             [blocks.big_lamp.looks.lit]\n[items.wrench]\nname = \"Wrench\"",
        )
        .expect("it is right");
        for part in [
            r#"#[doc = "Big \"Lamp\""] pub const BIG_LAMP: ::kubers_mod::Block"#,
            r#"Block::named("lamps:big_lamp")"#,
            "pub mod r#big_lamp {",
            r#"LIT: ::kubers_mod::Look = ::kubers_mod::Look::named("lit")"#,
            r#"Item::named("lamps:wrench")"#,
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
