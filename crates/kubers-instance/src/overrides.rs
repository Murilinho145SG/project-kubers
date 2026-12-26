//! The dependencies a player told NeoForge to disregard, in the
//! `[dependencyOverrides]` of its `config/fml.toml`.

use std::path::Path;

use kubers_core::{ModId, Waiver};
use toml::{Table, Value};

use crate::{InstanceError, read_optional};

pub(crate) fn read(mods_folder: &Path) -> Result<Vec<Waiver>, InstanceError> {
    let path = mods_folder.with_file_name("config").join("fml.toml");
    let Some(text) = read_optional(&path)? else {
        return Ok(Vec::new());
    };
    let config: Table =
        text.parse()
            .map_err(|error: toml::de::Error| InstanceError::Malformed {
                path,
                reason: error.message().to_owned(),
            })?;
    let Some(overrides) = config.get("dependencyOverrides").and_then(Value::as_table) else {
        return Ok(Vec::new());
    };
    Ok(overrides
        .iter()
        .flat_map(|(of, rules)| {
            let rules = rules
                .as_array()
                .map_or(std::slice::from_ref(rules), Vec::as_slice);
            // A rule starting with `+` only changes the loading order.
            rules
                .iter()
                .filter_map(Value::as_str)
                .filter_map(|rule| rule.strip_prefix('-'))
                .map(move |on| Waiver {
                    of: ModId::new(of),
                    on: ModId::new(on),
                })
        })
        .collect())
}
