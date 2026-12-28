//! Puts what a Fabric mod says of itself in `NeoForge`'s words.

use std::collections::BTreeMap;
use std::slice;

use kubers_core::{ModId, Side};
use serde::Deserialize;
use serde_json::Value as Json;
use toml::{Table, Value};

/// The part of `fabric.mod.json` that the game or other mods get to see.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Manifest {
    /// What the mod calls itself, which `NeoForge` may not allow.
    pub(crate) id: String,
    version: String,
    name: Option<String>,
    description: Option<String>,
    #[serde(default)]
    authors: Json,
    #[serde(default)]
    contact: BTreeMap<String, Json>,
    #[serde(default)]
    license: Json,
    #[serde(default)]
    icon: Json,
    #[serde(default)]
    provides: Vec<String>,
    #[serde(default)]
    entrypoints: BTreeMap<String, Json>,
    #[serde(default)]
    mixins: Vec<MixinConfig>,
    /// The file that opens up what the game keeps to itself.
    pub(crate) access_widener: Option<String>,
    #[serde(default)]
    custom: BTreeMap<String, Json>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum MixinConfig {
    Everywhere(String),
    OnSide {
        config: String,
        #[serde(default)]
        environment: Option<String>,
    },
}

impl MixinConfig {
    fn on(&self, side: Side) -> Option<&str> {
        let name = match side {
            Side::Client => "client",
            Side::Server => "server",
        };
        match self {
            Self::Everywhere(config) => Some(config),
            Self::OnSide {
                config,
                environment,
            } => environment
                .as_deref()
                .is_none_or(|only| only == "*" || only == name)
                .then_some(config),
        }
    }
}

impl Manifest {
    /// The files that list the mod's mixins, whatever side they are for.
    pub(crate) fn mixin_configs(&self) -> impl Iterator<Item = &str> {
        self.mixins.iter().map(|config| match config {
            MixinConfig::Everywhere(config) | MixinConfig::OnSide { config, .. } => config.as_str(),
        })
    }

    /// Writes the mod's `neoforge.mods.toml`.
    ///
    /// What only Fabric knows of goes in the mod's properties, where the port
    /// of Fabric's API looks for it. Dependencies are left out: they have been
    /// checked by now.
    ///
    /// `is_bundled` tells whether it came inside another mod, which can no
    /// longer be seen from where its jar is.
    pub(crate) fn to_neoforge(
        &self,
        id: &ModId,
        side: Side,
        mixin: &str,
        is_bundled: bool,
    ) -> String {
        let mut described = Table::new();
        let mut describe = |key: &str, text: Option<String>| {
            if let Some(text) = text.filter(|text| !text.is_empty()) {
                described.insert(key.into(), text.into());
            }
        };
        describe("modId", Some(id.to_string()));
        describe("version", Some(self.version.clone()));
        describe(
            "displayName",
            self.name.clone().or_else(|| Some(self.id.clone())),
        );
        describe("description", self.description.clone());
        describe("authors", Some(names(&self.authors).join(", ")));
        describe("logoFile", largest_icon(&self.icon));
        let homepage = self.contact.get("homepage").and_then(Json::as_str);
        describe("displayURL", homepage.map(str::to_owned));

        let mixins = self.mixins.iter().filter_map(|config| {
            Some(Value::Table(table([
                ("config", config.on(side)?.into()),
                ("behaviorVersion", mixin.into()),
            ])))
        });

        let license = match names(&self.license).join(", ") {
            // NeoForge refuses mods that do not name one.
            none if none.is_empty() => "Unknown".to_owned(),
            license => license,
        };
        let mut properties = self.properties();
        // The list of mods leaves these out.
        properties.insert("kubers:bundled".into(), is_bundled.into());
        table([
            ("modLoader", "javafml".into()),
            ("loaderVersion", "*".into()),
            ("license", license.into()),
            ("mods", vec![Value::Table(described)].into()),
            ("mixins", mixins.collect::<Vec<_>>().into()),
            (
                "modproperties",
                table([(id.as_str(), properties.into())]).into(),
            ),
        ])
        .to_string()
    }

    fn properties(&self) -> Table {
        let mut properties: Table = self
            .custom
            .iter()
            .filter_map(|(key, value)| Some((key.clone(), to_toml(value)?)))
            .collect();
        let known_as = [&self.id].into_iter().chain(&self.provides);
        properties.insert(
            "fabric:provides".into(),
            known_as.cloned().collect::<Vec<_>>().into(),
        );
        // NeoForge wants to know of every fluid what it is like, and stops when
        // a mod does not say so. This has the port of Fabric's API say it.
        properties.insert("sinytra:polyfill_fluid_types".into(), true.into());
        let entrypoints: Table = self
            .entrypoints
            .iter()
            .map(|(stage, value)| {
                let several = match value {
                    Json::Array(several) => several.as_slice(),
                    one => slice::from_ref(one),
                };
                let several: Vec<_> = several.iter().filter_map(entrypoint).collect();
                (stage.clone(), several.into())
            })
            .collect();
        properties.insert("fabric:entrypoints".into(), entrypoints.into());
        properties
    }
}

/// One of the places where a mod's code starts. The port of Fabric's API only
/// takes the long way of writing one when it names an adapter.
fn entrypoint(value: &Json) -> Option<Value> {
    match value.get("adapter") {
        Some(_) => to_toml(value),
        None => to_toml(value.get("value").unwrap_or(value)),
    }
}

fn table<const N: usize>(entries: [(&str, Value); N]) -> Table {
    entries
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect()
}

/// The names in what may be a name, a person or a list of either.
fn names(value: &Json) -> Vec<&str> {
    match value {
        Json::String(name) => vec![name],
        Json::Array(several) => several.iter().flat_map(names).collect(),
        Json::Object(person) => person.get("name").map_or_default(names),
        _ => Vec::new(),
    }
}

/// An icon is one file, or one for each of several widths.
fn largest_icon(icon: &Json) -> Option<String> {
    let file = match icon {
        Json::Object(by_width) => by_width
            .iter()
            .max_by_key(|(width, _)| width.parse::<u32>().unwrap_or(0))
            .map(|(_, file)| file)?,
        file => file,
    };
    file.as_str().map(str::to_owned)
}

/// TOML has no way to say nothing, so what is `null` is left out.
fn to_toml(value: &Json) -> Option<Value> {
    Some(match value {
        Json::Null => return None,
        Json::Bool(value) => (*value).into(),
        Json::Number(number) => match number.as_i64() {
            Some(whole) => whole.into(),
            None => number.as_f64()?.into(),
        },
        Json::String(text) => text.as_str().into(),
        Json::Array(items) => items.iter().filter_map(to_toml).collect::<Vec<_>>().into(),
        Json::Object(fields) => fields
            .iter()
            .filter_map(|(key, value)| Some((key.clone(), to_toml(value)?)))
            .collect::<Table>()
            .into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn convert(json: &str, side: Side) -> Table {
        let manifest: Manifest = kubers_manifest::parse(json).unwrap();
        manifest
            .to_neoforge(&ModId::new("big_drawers"), side, "0.17.4", true)
            .parse()
            .unwrap()
    }

    #[test]
    fn neoforge_learns_what_it_needs() {
        let toml = convert(
            r#"{
                "id": "big-drawers", "version": "2.0", "name": "Big Drawers",
                "authors": ["Ana", {"name": "Rui"}], "license": ["MIT"],
                "icon": {"16": "small.png", "128": "big.png"},
                "mixins": ["all.json", {"config": "c.json", "environment": "client"}]
            }"#,
            Side::Server,
        );
        assert_eq!(toml["license"].as_str(), Some("MIT"));
        let described = &toml["mods"][0];
        for (key, value) in [
            ("modId", "big_drawers"),
            ("version", "2.0"),
            ("displayName", "Big Drawers"),
            ("authors", "Ana, Rui"),
            ("logoFile", "big.png"),
        ] {
            assert_eq!(described[key].as_str(), Some(value), "{key}");
        }
        let mixins = toml["mixins"].as_array().unwrap();
        assert_eq!(mixins.len(), 1);
        assert_eq!(mixins[0]["config"].as_str(), Some("all.json"));
        assert_eq!(mixins[0]["behaviorVersion"].as_str(), Some("0.17.4"));
    }

    #[test]
    fn what_only_fabric_knows_goes_along() {
        let toml = convert(
            r#"{
                "id": "big-drawers", "version": "2.0", "provides": ["drawers"],
                "entrypoints": {
                    "main": ["a.Main", {"adapter": "kotlin", "value": "a.Other"}],
                    "client": "a.Client", "server": [{"value": "a.Server"}]
                },
                "custom": {"modmenu": {"badges": ["library"], "parent": null}}
            }"#,
            Side::Client,
        );
        assert_eq!(toml["license"].as_str(), Some("Unknown"));
        let properties = &toml["modproperties"]["big_drawers"];
        assert_eq!(properties["kubers:bundled"].as_bool(), Some(true));
        let known_as = properties["fabric:provides"].as_array().unwrap();
        assert_eq!(known_as[0].as_str(), Some("big-drawers"));
        assert_eq!(known_as[1].as_str(), Some("drawers"));
        let entrypoints = &properties["fabric:entrypoints"];
        assert_eq!(entrypoints["main"][0].as_str(), Some("a.Main"));
        assert_eq!(entrypoints["main"][1]["value"].as_str(), Some("a.Other"));
        assert_eq!(entrypoints["client"][0].as_str(), Some("a.Client"));
        assert_eq!(properties["modmenu"]["badges"][0].as_str(), Some("library"));
    }
}
