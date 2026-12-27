//! The `.krs` file itself: a zip with the mod's manifest, its program and the
//! files that the game takes from it.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::Path;

use serde_json::Value as Json;
use thiserror::Error;
use zip::result::ZipError;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::manifest::{self, Manifest};
use crate::mobs;
use crate::{bodies, fluids, gear};

/// Where the program is.
pub(crate) const PROGRAM: &str = "mod.wasm";

/// The folders whose files go to the game as they are.
pub(crate) const FOLDERS: [&str; 2] = ["assets", "data"];

/// More than any mod has, and little enough to hold in memory.
const LARGEST: u64 = 256 << 20;

/// What is wrong with a `.krs` file.
#[derive(Debug, Error)]
pub enum PackageError {
    /// The file cannot be read or written.
    #[error(transparent)]
    File(#[from] io::Error),
    /// It is no zip, or a damaged one.
    #[error("damaged file: {0}")]
    Damaged(#[from] ZipError),
    /// Something that every mod needs is not there.
    #[error("it has no {0}")]
    Missing(String),
    /// It says what it adds in the way that mods did before.
    #[error(
        "it has no {}: it was built with an older kubers, and has to be built again",
        manifest::PATH
    )]
    Old,
    /// The program is not one.
    #[error("{PROGRAM} is not a WebAssembly program")]
    NoProgram,
    /// What it says of itself makes no sense.
    #[error("what the mod adds makes no sense: {0}")]
    Manifest(String),
    /// The body of a creature cannot be used.
    #[error("{0}")]
    Body(String),
    /// It would take up too much memory.
    #[error("it is too big")]
    TooBig,
}

/// A mod as its author packed it.
#[derive(Debug)]
pub(crate) struct Package {
    pub(crate) manifest: Manifest,
    /// The manifest as it was written.
    text: String,
    pub(crate) program: Vec<u8>,
    /// The files for the game, by their paths.
    pub(crate) files: BTreeMap<String, Vec<u8>>,
    /// The bodies of creatures, as kubers' part in the game wants them.
    pub(crate) bodies: BTreeMap<String, Json>,
}

impl Package {
    pub(crate) fn new(
        text: String,
        program: Vec<u8>,
        files: BTreeMap<String, Vec<u8>>,
    ) -> Result<Self, PackageError> {
        let manifest = manifest::parse(&text).map_err(PackageError::Manifest)?;
        if !program.starts_with(b"\0asm") {
            return Err(PackageError::NoProgram);
        }
        let id = &manifest.id;
        let blocks = manifest.blocks.keys().map(|block| {
            let look = format!("assets/{id}/blockstates/{block}.json");
            (look, format!("assets/{id}/textures/block/{block}.png"))
        });
        let items = manifest.items.keys().map(|item| {
            let look = format!("assets/{id}/models/item/{item}.json");
            (look, format!("assets/{id}/textures/item/{item}.png"))
        });
        for (look, texture) in blocks.chain(items) {
            if !files.contains_key(&look) && !files.contains_key(&texture) {
                return Err(PackageError::Missing(texture));
            }
        }
        let mobs = manifest.mobs.keys().map(|mob| mobs::picture(id, mob));
        if let Some(texture) = gear::pictures(&manifest)
            .chain(mobs)
            .chain(fluids::pictures(&manifest))
            .find(|file| !files.contains_key(file))
        {
            return Err(PackageError::Missing(texture));
        }
        let made = bodies::files(&manifest, &files).map_err(PackageError::Body)?;
        Ok(Self {
            bodies: made,
            manifest,
            text,
            program,
            files,
        })
    }

    pub(crate) fn read(path: &Path) -> Result<Self, PackageError> {
        let mut archive = ZipArchive::new(BufReader::new(File::open(path)?))?;
        let mut left = LARGEST;
        let mut text = None;
        let mut program = None;
        let mut files = BTreeMap::new();
        for index in 0..archive.len() {
            let file = archive.by_index(index)?;
            let name = file.name()?.into_owned();
            let is_for_game = FOLDERS
                .iter()
                .any(|folder| name.starts_with(&format!("{folder}/")));
            if file.is_dir() || !(is_for_game || name == manifest::PATH || name == PROGRAM) {
                continue;
            }
            let mut bytes = Vec::new();
            // What the zip says of its sizes need not be true.
            file.take(left + 1).read_to_end(&mut bytes)?;
            left = left
                .checked_sub(bytes.len() as u64)
                .ok_or(PackageError::TooBig)?;
            match name.as_str() {
                manifest::PATH => text = Some(String::from_utf8_lossy(&bytes).into_owned()),
                PROGRAM => program = Some(bytes),
                _ => {
                    files.insert(name, bytes);
                }
            }
        }
        Self::new(
            text.ok_or(PackageError::Old)?,
            program.ok_or_else(|| PackageError::Missing(PROGRAM.to_owned()))?,
            files,
        )
    }

    pub(crate) fn write(&self, path: &Path) -> Result<(), PackageError> {
        let own = [
            (manifest::PATH, self.text.as_bytes()),
            (PROGRAM, &self.program),
        ];
        let files = self
            .files
            .iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()));
        write_zip(path, own.into_iter().chain(files))
    }
}

/// Writes a zip under another name first, so that what has the right one is
/// always whole.
pub(crate) fn write_zip<'a>(
    path: &Path,
    files: impl IntoIterator<Item = (&'a str, &'a [u8])>,
) -> Result<(), PackageError> {
    let mut unfinished = path.as_os_str().to_owned();
    unfinished.push(".new");
    let mut zip = ZipWriter::new(BufWriter::new(File::create(&unfinished)?));
    for (name, bytes) in files {
        zip.start_file(name, SimpleFileOptions::default())?;
        zip.write_all(bytes)?;
    }
    zip.finish()?.flush()?;
    std::fs::rename(unfinished, path)?;
    Ok(())
}
