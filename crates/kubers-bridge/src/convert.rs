//! Turns a Fabric mod's jar into one that `NeoForge` loads.

use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use kubers_core::{Mod, Side};
use serde_json::{Value as Json, json};
use thiserror::Error;
use zip::result::ZipError;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::manifest::Manifest;

const PACK: &str = "pack.mcmeta";
const NEOFORGE_MANIFEST: &str = "META-INF/neoforge.mods.toml";

/// Goes up whenever the same jar would be converted another way.
const REVISION: u32 = 7;

/// Where a converted jar lists its classes with something for one side only.
/// Finding them means unpacking every class, which is done only once.
const MARKED: &str = "META-INF/kubers-marked.txt";

/// How the marks for that begin, in `OtherSide.java` too.
const MARK: &[u8] = b"Lnet/fabricmc/api/Environment";

/// A mod could not be made into one that `NeoForge` loads.
#[derive(Debug, Error)]
pub(crate) enum ConvertError {
    #[error(transparent)]
    Jar(#[from] ZipError),
    #[error(transparent)]
    File(#[from] io::Error),
    #[error("its manifest is malformed: {0}")]
    Manifest(#[from] serde_json::Error),
}

/// A mod, ready for `NeoForge`.
#[derive(Debug)]
pub(crate) struct Converted {
    pub(crate) jar: PathBuf,
    /// What the mod calls itself.
    pub(crate) fabric_id: String,
    /// The packages that its mixins are in.
    pub(crate) mixins: Vec<String>,
    /// The file in there that opens up what the game keeps to itself.
    pub(crate) access_widener: Option<String>,
    /// The classes with something in them that is for one side only.
    pub(crate) marked: Vec<String>,
}

/// Converts a jar into `folder`, unless that has been done before.
pub(crate) fn convert(
    each: &Mod,
    jar: &Path,
    side: Side,
    folder: &Path,
) -> Result<Converted, ConvertError> {
    let mut archive = ZipArchive::new(BufReader::new(File::open(jar)?))?;
    let mut text = String::new();
    archive
        .by_name(kubers_manifest::PATH)?
        .read_to_string(&mut text)?;
    let manifest: Manifest = kubers_manifest::parse(&text)?;

    let mut configs = Vec::new();
    for name in manifest.mixin_configs() {
        // Mixin itself says so when one is missing.
        if let Ok(mut file) = archive.by_name(name) {
            let mut text = String::new();
            file.read_to_string(&mut text)?;
            configs.push((name, kubers_manifest::parse::<Json>(&text)?));
        }
    }

    let pack = pack_for_fabric(&mut archive);

    let checksum = checksum(&mut archive)?;
    let is_bundled = !each.source.inside.is_empty();
    let bundled = if is_bundled { "-bundled" } else { "" };
    let converted = folder.join(format!(
        "{}-{checksum:08x}-{REVISION}{bundled}.jar",
        each.id
    ));
    if !converted.exists() {
        let toml = manifest.to_neoforge(&each.id, side, mixin_version(each), is_bundled);
        fs::create_dir_all(folder)?;
        // Never leaves half a jar under the name that says it is whole.
        let unfinished = converted.with_extension("new");
        let mut changed: Vec<_> = configs
            .iter()
            .map(|(name, config)| (*name, tolerant(config.clone())))
            .collect();
        changed.extend(pack.map(|pack| (PACK, pack)));
        write(&mut archive, &toml, &changed, &unfinished)?;
        fs::rename(unfinished, &converted)?;
    }
    let mut marked = String::new();
    ZipArchive::new(BufReader::new(File::open(&converted)?))?
        .by_name(MARKED)?
        .read_to_string(&mut marked)?;
    Ok(Converted {
        jar: converted,
        mixins: configs
            .iter()
            .filter_map(|(_, config)| Some(config.get("package")?.as_str()?.to_owned()))
            .collect(),
        fabric_id: manifest.id,
        access_widener: manifest.access_widener,
        marked: marked.lines().map(str::to_owned).collect(),
    })
}

/// The version of Mixin whose ways the mod gets. `NeoForge` stops when asked for
/// those of an older one than this first, or of a newer one than it has.
fn mixin_version(each: &Mod) -> &'static str {
    match kubers_manifest::mixin_version(each) {
        "0.17.4" | "0.17.5" => "0.17.4",
        _ => "0.17.1",
    }
}

/// Tells jars apart by the checksums they list, without reading them whole.
fn checksum(archive: &mut ZipArchive<BufReader<File>>) -> Result<u32, ZipError> {
    let mut sum = 0_u32;
    for index in 0..archive.len() {
        let checksum = archive.by_index_raw(index)?.crc32();
        sum = sum.rotate_left(5).wrapping_mul(31).wrapping_add(checksum);
    }
    Ok(sum)
}

fn write(
    archive: &mut ZipArchive<BufReader<File>>,
    toml: &str,
    changed: &[(&str, Json)],
    to: &Path,
) -> Result<(), ConvertError> {
    let mut jar = ZipWriter::new(BufWriter::new(File::create(to)?));
    for index in 0..archive.len() {
        let file = archive.by_index_raw(index)?;
        let name = file.name()?;
        if !file.is_dir() && stays(&name) && !changed.iter().any(|(other, _)| *other == name) {
            jar.raw_copy_file(file)?;
        }
    }
    for (name, json) in changed {
        jar.start_file(*name, SimpleFileOptions::default())?;
        jar.write_all(&serde_json::to_vec(json)?)?;
    }
    jar.start_file(NEOFORGE_MANIFEST, SimpleFileOptions::default())?;
    jar.write_all(toml.as_bytes())?;
    jar.start_file(MARKED, SimpleFileOptions::default())?;
    jar.write_all(marked_classes(archive)?.join("\n").as_bytes())?;
    jar.finish()?.flush()?;
    Ok(())
}

fn marked_classes(archive: &mut ZipArchive<BufReader<File>>) -> Result<Vec<String>, ConvertError> {
    let mut marked = Vec::new();
    let mut bytes = Vec::new();
    for index in 0..archive.len() {
        let mut file = archive.by_index(index)?;
        let name = file.name()?.into_owned();
        let Some(class) = name.strip_suffix(".class") else {
            continue;
        };
        bytes.clear();
        file.read_to_end(&mut bytes)?;
        if bytes.windows(MARK.len()).any(|found| found == MARK) {
            marked.push(class.to_owned());
        }
    }
    Ok(marked)
}

/// What a mod's resources say about themselves, without what is meant for
/// `NeoForge` alone. Mods for both put that in the jars of both, but the code it
/// counts on only in one. Gives nothing when there is no need for a change.
fn pack_for_fabric(archive: &mut ZipArchive<BufReader<File>>) -> Option<Json> {
    let mut text = String::new();
    archive.by_name(PACK).ok()?.read_to_string(&mut text).ok()?;
    let mut pack: Json = kubers_manifest::parse(&text).ok()?;
    pack.as_object_mut()?.remove("neoforge:overlays")?;
    Some(pack)
}

/// Has the mixins of a config do without the places in the game that `NeoForge`
/// has changed. Mixin would stop the game, most often for some small thing.
/// `LostInjections` says in the log which ones came to nothing, and Mixin which
/// it could not apply at all.
fn tolerant(mut config: Json) -> Json {
    if let Some(config) = config.as_object_mut() {
        config.insert("required".into(), false.into());
        let injectors = config.entry("injectors").or_insert_with(|| json!({}));
        if let Some(injectors) = injectors.as_object_mut() {
            injectors.insert("defaultRequire".into(), 0.into());
        }
    }
    config
}

/// Bundled jars load from elsewhere, and a signature would no longer hold.
fn stays(file: &str) -> bool {
    let is_signature = file.strip_prefix("META-INF/").is_some_and(|name| {
        !name.contains('/')
            && Path::new(name).extension().is_some_and(|extension| {
                ["SF", "RSA", "DSA", "EC"]
                    .iter()
                    .any(|signature| extension.eq_ignore_ascii_case(signature))
            })
    });
    !is_signature && !file.starts_with("META-INF/jars/") && file != NEOFORGE_MANIFEST
}
