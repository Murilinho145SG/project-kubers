//! The command that starts the game.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::version::{Argument, Version};

/// Who plays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    /// The name in the game.
    pub name: String,
    /// The UUID, without dashes.
    pub uuid: String,
    /// What Mojang's servers know the player by, if they do.
    pub token: Option<String>,
}

/// A version that is ready to be started.
#[derive(Debug)]
pub struct Start {
    pub(crate) java: PathBuf,
    pub(crate) class_path: Vec<PathBuf>,
    pub(crate) logging: Option<String>,
    pub(crate) natives: PathBuf,
    pub(crate) assets: PathBuf,
    pub(crate) version: Version,
}

impl Start {
    /// The command for a player and the folder of an instance's game, which
    /// it has to be run in. `memory` is in megabytes.
    #[must_use]
    pub fn command(&self, player: &Player, game: &Path, memory: u32) -> Vec<OsString> {
        let version = &self.version;
        let class_path = std::env::join_paths(&self.class_path);
        // Only a path with the separator in it fails, which nobody can use.
        let class_path = class_path
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let assets_index = version.asset_index.id.clone().unwrap_or_default();
        let kind = if player.token.is_some() {
            "msa"
        } else {
            "legacy"
        };
        let token = player.token.as_deref().unwrap_or("offline");
        let [natives, assets, game] =
            [&self.natives, &self.assets, game].map(|path| path.to_string_lossy().into_owned());
        let values = [
            ("${auth_player_name}", player.name.as_str()),
            ("${auth_uuid}", &player.uuid),
            ("${auth_access_token}", token),
            ("${auth_session}", token),
            ("${user_type}", kind),
            ("${user_properties}", "{}"),
            ("${clientid}", ""),
            ("${auth_xuid}", ""),
            ("${version_name}", &version.id),
            ("${version_type}", &version.kind),
            ("${game_directory}", &game),
            ("${assets_root}", &assets),
            ("${game_assets}", &assets),
            ("${assets_index_name}", &assets_index),
            ("${natives_directory}", &natives),
            ("${launcher_name}", "kubers"),
            ("${launcher_version}", env!("CARGO_PKG_VERSION")),
            ("${classpath}", &class_path),
        ];
        let fill = |argument: &str| {
            // Once only: a value that looks like a name stays what it is.
            let value = values.iter().find(|(name, _)| argument.contains(name));
            value.map_or(argument.to_owned(), |(name, value)| {
                argument.replace(name, value)
            })
        };

        let mut command: Vec<OsString> = vec![self.java.clone().into()];
        command.push(format!("-Xmx{memory}M").into());
        let (jvm, own) = match (&version.arguments, &version.minecraft_arguments) {
            (Some(arguments), _) => (texts(&arguments.jvm), texts(&arguments.game)),
            (None, own) => {
                let jvm = [
                    "-Djava.library.path=${natives_directory}",
                    "-cp",
                    "${classpath}",
                ];
                let own = own.as_deref().unwrap_or_default();
                (jvm.to_vec(), own.split_whitespace().collect())
            }
        };
        command.extend(jvm.into_iter().map(fill).map(OsString::from));
        command.extend(self.logging.clone().map(OsString::from));
        command.push(version.main_class.clone().into());
        command.extend(own.into_iter().map(fill).map(OsString::from));
        command
    }
}

fn texts(arguments: &[Argument]) -> Vec<&str> {
    let texts = arguments.iter().flat_map(Argument::values);
    texts.map(String::as_str).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start(arguments: &str) -> Start {
        let version = format!(
            r#"{{"id":"1.0","type":"release","releaseTime":"","mainClass":"Main","libraries":[],
            "downloads":{{"client":{{"sha1":"","size":1,"url":""}}}},
            "assetIndex":{{"id":"5","sha1":"","size":1,"url":""}},{arguments}}}"#
        );
        Start {
            java: "/java".into(),
            class_path: vec!["/a.jar".into(), "/b.jar".into()],
            logging: Some("-Dlog=x".into()),
            natives: "/natives".into(),
            assets: "/assets".into(),
            version: serde_json::from_str(&version).unwrap(),
        }
    }

    fn command(arguments: &str, name: &str) -> String {
        let player = Player {
            name: name.into(),
            uuid: "00".into(),
            token: None,
        };
        let command = start(arguments).command(&player, Path::new("/my game"), 2048);
        let command: Vec<String> = command
            .into_iter()
            .map(|argument| argument.into_string().unwrap())
            .collect();
        command.join("|")
    }

    #[test]
    #[cfg(unix)]
    fn old_and_new_versions_are_started_alike() {
        let new = r#""arguments":{
            "jvm":["-Dnatives=${natives_directory}",
                {"rules":[{"action":"allow","os":{"name":"amiga"}}],"value":"-Damiga"},
                "-cp","${classpath}"],
            "game":["--username","${auth_player_name}","--gameDir","${game_directory}",
                {"rules":[{"action":"allow","features":{"is_demo_user":true}}],"value":"--demo"}]}"#;
        assert_eq!(
            command(new, "${auth_uuid}"),
            "/java|-Xmx2048M|-Dnatives=/natives|-cp|/a.jar:/b.jar|-Dlog=x|Main|\
             --username|${auth_uuid}|--gameDir|/my game"
        );
        let old =
            r#""minecraftArguments":"--uuid ${auth_uuid} --accessToken ${auth_access_token}""#;
        assert_eq!(
            command(old, "Someone"),
            "/java|-Xmx2048M|-Djava.library.path=/natives|-cp|/a.jar:/b.jar|-Dlog=x|Main|\
             --uuid|00|--accessToken|offline"
        );
    }
}
