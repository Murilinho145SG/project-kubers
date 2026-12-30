//! Who may use the game's commands. That is in the game's own file, so that both
//! engines know the same operators.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};

use crate::people::dashed;
use crate::whole::write_whole;

/// What the game asks of whoever changes the world with commands.
pub(crate) const BUILDER: u8 = 2;
/// The owner of the server.
pub(crate) const OWNER: u8 = 4;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Operator {
    uuid: String,
    name: String,
    /// From 1 to 4, each of which may do more.
    level: u8,
    #[serde(rename = "bypassesPlayerLimit", default)]
    comes_in_when_full: bool,
}

#[derive(Debug)]
pub(crate) struct Operators {
    file: PathBuf,
    /// What new ones may do.
    level: u8,
    /// Nothing when the file cannot be read. Then nobody is one, and it is not
    /// written over.
    all: Mutex<Option<Vec<Operator>>>,
}

impl Operators {
    pub(crate) fn open(file: PathBuf, level: u8, note: fn(&str)) -> Self {
        let all = match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(io::Error::from),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(error),
        };
        if let Err(error) = &all {
            let file = file.display();
            note(&format!(
                "cannot read {file}, so nobody is an operator: {error}"
            ));
        }
        Self {
            file,
            level: level.min(OWNER),
            all: Mutex::new(all.ok()),
        }
    }

    fn all(&self) -> MutexGuard<'_, Option<Vec<Operator>>> {
        self.all.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What someone may do, which is 0 for who is no operator.
    pub(crate) fn level(&self, uuid: u128) -> u8 {
        let uuid = dashed(uuid);
        let all = self.all();
        let mut all = all.iter().flatten();
        let found = all.find(|it| it.uuid == uuid);
        found.map_or(0, |it| it.level.min(OWNER))
    }

    /// Changes who they are and writes it down, or does neither. Gives whether
    /// anything changed.
    fn change(&self, change: impl FnOnce(&mut Vec<Operator>)) -> io::Result<bool> {
        let mut all = self.all();
        let Some(old) = &*all else {
            return Err(io::Error::other("it could not be read"));
        };
        let mut new = old.clone();
        change(&mut new);
        if new == *old {
            return Ok(false);
        }
        write_whole(&self.file, &serde_json::to_vec_pretty(&new)?)?;
        *all = Some(new);
        Ok(true)
    }

    /// Gives whether they were none yet.
    pub(crate) fn add(&self, uuid: u128, name: &str) -> io::Result<bool> {
        let uuid = dashed(uuid);
        self.change(|all| {
            if all.iter().all(|it| it.uuid != uuid) {
                all.push(Operator {
                    uuid,
                    name: name.to_owned(),
                    level: self.level,
                    comes_in_when_full: false,
                });
            }
        })
    }

    /// Gives whether they were one.
    pub(crate) fn remove(&self, uuid: u128) -> io::Result<bool> {
        let uuid = dashed(uuid);
        self.change(|all| all.retain(|it| it.uuid != uuid))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_game_wrote_is_kept() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("ops.json");
        let theirs = r#"[{"uuid":"00000000-0000-0000-0000-000000000007","name":"Eva","level":3,"bypassesPlayerLimit":true}]"#;
        fs::write(&file, theirs).unwrap();
        let open = || Operators::open(file.clone(), 2, |text| panic!("{text}"));
        let operators = open();
        assert_eq!([7, 8].map(|it| operators.level(it)), [3, 0]);
        assert!(operators.add(8, "Ana").unwrap());
        assert!(!operators.add(8, "Ana").unwrap());
        assert_eq!([7, 8].map(|it| open().level(it)), [3, 2]);
        assert!(fs::read_to_string(&file).unwrap().contains("true"));
        assert!(operators.remove(7).unwrap());
        assert!(!operators.remove(7).unwrap());
        assert_eq!([7, 8].map(|it| open().level(it)), [0, 2]);
    }

    #[test]
    fn a_file_that_makes_no_sense_stays_as_it_is() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("ops.json");
        fs::write(&file, "[{").unwrap();
        let operators = Operators::open(file.clone(), 4, |_| {});
        assert!(operators.add(8, "Ana").is_err());
        assert_eq!(operators.level(8), 0);
        assert_eq!(fs::read_to_string(&file).unwrap(), "[{");
    }
}
