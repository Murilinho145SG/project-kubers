//! The dedicated server, which Mojang publishes as one jar with the game and
//! its libraries inside.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use kubers_files::write_whole;
use kubers_net::Progress;
use zip::ZipArchive;
use zip::result::ZipError;

use crate::{Minecraft, MinecraftError, Step, download, inside};

/// The lists of what the jar holds, each in a folder of the same name. The
/// server's own class path begins with the first too.
const LISTS: [&str; 2] = ["versions", "libraries"];

/// A dedicated server that is ready to be started.
#[derive(Debug)]
pub struct ServerStart {
    java: PathBuf,
    class_path: Vec<PathBuf>,
}

impl Minecraft {
    /// Gets a dedicated server ready to be started, as [`Minecraft::prepare`]
    /// does the game.
    ///
    /// # Errors
    ///
    /// Fails when something cannot be downloaded or written, or the version is
    /// from before 1.18, when servers were packed in another way.
    pub fn prepare_server(
        &self,
        id: &str,
        progress: &Progress,
        step: impl Fn(Step),
    ) -> Result<ServerStart, MinecraftError> {
        step(Step::Looking);
        let version = self.version(id, progress)?;
        let missing = || MinecraftError::NoServer(id.to_owned());
        let server = version.downloads.server.as_ref().ok_or_else(missing)?;

        step(Step::Java);
        let java = self.java(&version, progress)?;

        step(Step::Game);
        let folder = inside(&self.folder.join("servers"), id)?;
        let jar = folder.join("server.jar");
        self.net
            .fetch(vec![download(server, jar.clone())], progress)?;
        let class_path = unpack(&jar, &folder)?.ok_or_else(missing)?;
        Ok(ServerStart { java, class_path })
    }
}

impl ServerStart {
    /// The command, to be run in the server's folder. `memory` is in
    /// megabytes, and `port` where the server listens.
    #[must_use]
    pub fn command(&self, memory: u32, port: u16) -> Vec<OsString> {
        // Only a path with the separator in it fails, which nobody can use.
        let class_path = std::env::join_paths(&self.class_path).unwrap_or_default();
        vec![
            self.java.clone().into(),
            format!("-Xmx{memory}M").into(),
            "-cp".into(),
            class_path,
            "net.minecraft.server.Main".into(),
            "--port".into(),
            port.to_string().into(),
            // Its window would be of no use beside kubers.
            "nogui".into(),
        ]
    }
}

/// Gives the paths of what was in the jar, or nothing when it is not packed in
/// the way that is known.
fn unpack(jar: &Path, folder: &Path) -> Result<Option<Vec<PathBuf>>, MinecraftError> {
    let failed = |error: ZipError| MinecraftError::file(jar)(error.into());
    let file = File::open(jar).map_err(MinecraftError::file(jar))?;
    let mut zip = ZipArchive::new(file).map_err(failed)?;
    let mut class_path = Vec::new();
    for list in LISTS {
        let mut listed = String::new();
        match zip.by_name(&format!("META-INF/{list}.list")) {
            Err(ZipError::FileNotFound) => return Ok(None),
            file => file.map_err(failed)?.read_to_string(&mut listed),
        }
        .map_err(MinecraftError::file(jar))?;
        // A checksum, a name and a path, with tabs between.
        for name in listed.lines().filter_map(|line| line.split('\t').nth(2)) {
            let path = inside(&folder.join(list), name)?;
            let mut packed = zip
                .by_name(&format!("META-INF/{list}/{name}"))
                .map_err(failed)?;
            let is_there = fs::metadata(&path).is_ok_and(|there| there.len() == packed.size());
            if !is_there {
                let mut bytes = Vec::new();
                io::copy(&mut packed, &mut bytes).map_err(MinecraftError::file(jar))?;
                write_whole(&path, &bytes).map_err(MinecraftError::file(&path))?;
            }
            class_path.push(path);
        }
    }
    Ok(Some(class_path))
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    use super::*;

    fn unpacked(files: &[(&str, &str)]) -> (tempfile::TempDir, Option<Vec<PathBuf>>) {
        let folder = tempfile::tempdir().unwrap();
        let jar = folder.path().join("server.jar");
        let mut zip = ZipWriter::new(File::create(&jar).unwrap());
        for (name, text) in files {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
        let paths = unpack(&jar, folder.path()).unwrap();
        (folder, paths)
    }

    #[test]
    fn the_game_and_its_libraries_come_out_of_the_servers_jar() {
        let (folder, paths) = unpacked(&[
            ("META-INF/versions.list", "00\t1\t1/server-1.jar"),
            ("META-INF/libraries.list", "00\ta:a:1\ta/a-1.jar\n"),
            ("META-INF/versions/1/server-1.jar", "game"),
            ("META-INF/libraries/a/a-1.jar", "library"),
        ]);
        let paths = paths.unwrap();
        let game = folder.path().join("versions/1/server-1.jar");
        let library = folder.path().join("libraries/a/a-1.jar");
        assert_eq!(paths, [game.clone(), library.clone()]);
        assert_eq!(fs::read(game).unwrap(), b"game");
        assert_eq!(fs::read(library).unwrap(), b"library");
    }

    #[test]
    fn a_server_that_is_packed_in_another_way_is_told_apart() {
        assert_eq!(unpacked(&[("net/minecraft/Old.class", "")]).1, None);
    }
}
