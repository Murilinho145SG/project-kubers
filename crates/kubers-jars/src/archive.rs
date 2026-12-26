use std::borrow::Cow;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufReader, Cursor, Read, Seek};
use std::path::Path;

use thiserror::Error;
use zip::ZipArchive;
use zip::result::ZipError;

/// A jar that cannot be made sense of.
#[derive(Debug, Error)]
pub(crate) enum JarError {
    #[error("cannot open the file: {0}")]
    Open(#[from] io::Error),
    #[error("damaged jar: {0}")]
    Damaged(#[from] ZipError),
    #[error("cannot read {path} in the jar: {source}")]
    Entry { path: String, source: io::Error },
    #[error("{path} in the jar is malformed: {reason}")]
    Manifest { path: &'static str, reason: String },
}

trait ReadSeek: Read + Seek {}
impl<T: Read + Seek> ReadSeek for T {}

/// A jar, on disk or inside another one.
pub(crate) struct Archive {
    zip: ZipArchive<Box<dyn ReadSeek>>,
}

impl Archive {
    pub(crate) fn open(path: &Path) -> Result<Self, JarError> {
        Self::new(Box::new(BufReader::new(File::open(path)?)))
    }

    fn new(reader: Box<dyn ReadSeek>) -> Result<Self, JarError> {
        Ok(Self {
            zip: ZipArchive::new(reader)?,
        })
    }

    pub(crate) fn open_inner(&mut self, path: &str) -> Result<Self, JarError> {
        let bytes = self.read(path)?.ok_or_else(|| JarError::Entry {
            path: path.to_owned(),
            source: io::ErrorKind::NotFound.into(),
        })?;
        Self::new(Box::new(Cursor::new(bytes)))
    }

    pub(crate) fn contains(&self, path: &str) -> bool {
        self.zip.index_for_name(path).is_some()
    }

    /// The files in the jar, but for those whose name cannot be read.
    pub(crate) fn paths(&self) -> impl Iterator<Item = Cow<'_, str>> {
        self.zip.file_names().filter_map(Result::ok)
    }

    pub(crate) fn read(&mut self, path: &str) -> Result<Option<Vec<u8>>, JarError> {
        let mut entry = match self.zip.by_name(path) {
            Ok(entry) => entry,
            Err(ZipError::FileNotFound) => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        let mut bytes = Vec::new();
        entry
            .read_to_end(&mut bytes)
            .map_err(|source| JarError::Entry {
                path: path.to_owned(),
                source,
            })?;
        Ok(Some(bytes))
    }

    /// The checksum of a file, without reading it.
    pub(crate) fn checksum(&mut self, path: &str) -> Result<Option<u32>, JarError> {
        match self.zip.by_name(path) {
            Ok(entry) => Ok(Some(entry.crc32())),
            Err(ZipError::FileNotFound) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    /// Reads a text file, without the byte order mark some editors leave.
    pub(crate) fn read_text(&mut self, path: &str) -> Result<Option<String>, JarError> {
        Ok(self.read(path)?.map(|bytes| {
            let text = String::from_utf8_lossy(&bytes);
            text.strip_prefix('\u{feff}').unwrap_or(&text).to_owned()
        }))
    }

    /// The main attributes of the jar's `MANIFEST.MF`.
    pub(crate) fn attributes(&mut self) -> Result<HashMap<String, String>, JarError> {
        let text = self.read_text("META-INF/MANIFEST.MF")?.unwrap_or_default();
        // Long values go on in the next line, which then starts with a space.
        let text = text.replace("\r\n", "\n").replace("\n ", "");
        Ok(text
            .lines()
            .take_while(|line| !line.is_empty())
            .filter_map(|line| line.split_once(": "))
            .map(|(name, value)| (name.to_owned(), value.trim().to_owned()))
            .collect())
    }
}
