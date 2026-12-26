//! Finds the mods that hold the classes a crash names.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use kubers_core::{ClassHolders, Holder, Loader, ModId, ModRef, Source};

use crate::archive::{Archive, JarError};
use crate::{ReadFolderError, file_name, list_jars, manifest, on_every_core};

/// The classes looked for, by the folder they sit in within a jar.
type Wanted<'a> = HashMap<String, Vec<&'a str>>;

/// Finds which mods hold some classes, given by name with dots. The loaders
/// are the ones whose mods load, the installed one first.
///
/// Jars that cannot be read are passed over: something else reports them.
///
/// # Errors
///
/// Fails when the folder itself cannot be listed.
pub fn find_holders(
    folder: &Path,
    loaders: &[Loader],
    classes: &BTreeSet<String>,
) -> Result<ClassHolders, ReadFolderError> {
    let mut wanted = Wanted::new();
    for class in classes {
        if let Some((package, name)) = class.rsplit_once('.') {
            wanted
                .entry(package.replace('.', "/"))
                .or_default()
                .push(name);
        }
    }

    let found = on_every_core(&list_jars(folder)?, |path| {
        let file = file_name(path);
        let whole_file = ModRef {
            id: ModId::new(&file),
            name: file.clone(),
            version: String::new(),
            source: Source {
                file,
                inside: Vec::new(),
            },
        };
        let mut found = ClassHolders::new();
        // What was found before an error still holds.
        let _ = Archive::open(path).and_then(|mut archive| {
            search(&mut archive, &whole_file, loaders, &wanted, &mut found)
        });
        found
    });

    let mut holders = ClassHolders::new();
    for (class, holder) in found.into_iter().flatten() {
        keep_better(&mut holders, class, holder);
    }
    Ok(holders)
}

/// Searches an archive and the ones inside it. Those that are not mods
/// belong to the mod around them.
fn search(
    archive: &mut Archive,
    around: &ModRef,
    loaders: &[Loader],
    wanted: &Wanted<'_>,
    found: &mut ClassHolders,
) -> Result<(), JarError> {
    let loader = manifest::choose(archive, loaders);
    let declared = manifest::read(archive, &around.source, loader)?.declared;
    let owner = declared.mods.into_iter().next().map_or_else(
        || around.clone(),
        |each| ModRef {
            id: each.id,
            name: each.name,
            version: each.version,
            source: each.source,
        },
    );

    for path in archive.paths() {
        let Some((package, file)) = path.rsplit_once('/') else {
            continue;
        };
        let (Some(names), Some(class)) = (wanted.get(package), file.strip_suffix(".class")) else {
            continue;
        };
        for name in names {
            let holder = Holder {
                holder: owner.clone(),
                has_class: *name == class,
            };
            keep_better(
                found,
                format!("{}.{name}", package.replace('/', ".")),
                holder,
            );
        }
    }

    let loaders = manifest::inside(loader, loaders);
    for path in declared.bundled {
        let mut inner = archive.open_inner(&path)?;
        let mut around = owner.clone();
        around.source.inside.push(path);
        search(&mut inner, &around, loaders, wanted, found)?;
    }
    Ok(())
}

/// Having the class beats having only its neighbours.
fn keep_better(holders: &mut ClassHolders, class: String, holder: Holder) {
    let known = holders.entry(class).or_insert_with(|| holder.clone());
    if holder.has_class && !known.has_class {
        *known = holder;
    }
}
