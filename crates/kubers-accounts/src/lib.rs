//! The accounts that a player has in kubers, and the one in use.

use std::path::{Path, PathBuf};
use std::{fs, io};

use kubers_files::write_whole;
use md5::{Digest, Md5};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// The accounts could not be changed.
#[derive(Debug, Error)]
pub enum AccountError {
    /// The game does not take the name.
    #[error("a name has 3 to 16 letters without accents, digits or _")]
    Name,
    /// There is such an account already.
    #[error("there is an account with this name already")]
    Taken,
    /// The file with the accounts cannot be read or written.
    #[error("cannot use {}: {source}", path.display())]
    File {
        /// The file.
        path: PathBuf,
        /// What went wrong.
        source: io::Error,
    },
}

/// An account to play with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    /// The player's name.
    pub name: String,
    /// What worlds know the player by, without dashes.
    pub uuid: String,
    /// Where it comes from.
    pub kind: Kind,
}

/// Where an account comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Only a name. Servers that ask Mojang do not let it in.
    Offline,
}

impl Account {
    /// Makes an account out of a name.
    ///
    /// Its UUID is the one that the game's own servers give players when they
    /// do not ask Mojang, and other launchers too. So worlds that come from
    /// there know the player.
    ///
    /// # Errors
    ///
    /// Fails when the game does not take the name.
    pub fn offline(name: &str) -> Result<Self, AccountError> {
        if !is_name(name) {
            return Err(AccountError::Name);
        }
        let mut uuid: [u8; 16] = Md5::digest(format!("OfflinePlayer:{name}")).into();
        uuid[6] = uuid[6] & 0x0f | 0x30;
        uuid[8] = uuid[8] & 0x3f | 0x80;
        Ok(Self {
            name: name.to_owned(),
            uuid: format!("{:032x}", u128::from_be_bytes(uuid)),
            kind: Kind::Offline,
        })
    }
}

/// Whether the game takes a name for a player.
#[must_use]
pub fn is_name(name: &str) -> bool {
    let is_right = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
    (3..=16).contains(&name.len()) && name.chars().all(is_right)
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Saved {
    accounts: Vec<Account>,
    used: usize,
}

/// All accounts, kept in a file.
#[derive(Debug)]
pub struct Accounts {
    path: PathBuf,
    saved: Saved,
}

impl Accounts {
    /// Reads the accounts, of which there are none before the file is there.
    ///
    /// # Errors
    ///
    /// Fails when the file is there but cannot be read.
    pub fn open(path: &Path) -> Result<Self, AccountError> {
        let failed = |source| AccountError::File {
            path: path.to_owned(),
            source,
        };
        let saved = match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|error| failed(error.into()))?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Saved::default(),
            Err(error) => return Err(failed(error)),
        };
        Ok(Self {
            path: path.to_owned(),
            saved,
        })
    }

    /// All of them, in the order they were added.
    #[must_use]
    pub fn all(&self) -> &[Account] {
        &self.saved.accounts
    }

    /// The one to play with.
    #[must_use]
    pub fn used(&self) -> Option<&Account> {
        self.saved.accounts.get(self.saved.used)
    }

    /// Adds an account, which becomes the one in use.
    ///
    /// # Errors
    ///
    /// Fails when it is there already or the file cannot be written.
    pub fn add(&mut self, account: Account) -> Result<(), AccountError> {
        if self
            .saved
            .accounts
            .iter()
            .any(|other| other.uuid == account.uuid)
        {
            return Err(AccountError::Taken);
        }
        self.saved.accounts.push(account);
        self.saved.used = self.saved.accounts.len() - 1;
        self.save()
    }

    /// Plays with another account from now on.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be written.
    pub fn choose(&mut self, uuid: &str) -> Result<(), AccountError> {
        if let Some(at) = self.position(uuid) {
            self.saved.used = at;
        }
        self.save()
    }

    /// Forgets an account. Its worlds are not touched.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be written.
    pub fn remove(&mut self, uuid: &str) -> Result<(), AccountError> {
        if let Some(at) = self.position(uuid) {
            self.saved.accounts.remove(at);
            if self.saved.used > at || self.saved.used == self.saved.accounts.len() {
                self.saved.used = self.saved.used.saturating_sub(1);
            }
        }
        self.save()
    }

    fn position(&self, uuid: &str) -> Option<usize> {
        self.saved
            .accounts
            .iter()
            .position(|account| account.uuid == uuid)
    }

    fn save(&self) -> Result<(), AccountError> {
        let failed = |source| AccountError::File {
            path: self.path.clone(),
            source,
        };
        let bytes = serde_json::to_vec_pretty(&self.saved).map_err(|error| failed(error.into()))?;
        write_whole(&self.path, &bytes).map_err(failed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_players_are_who_the_game_takes_them_for() {
        // What Java's UUID.nameUUIDFromBytes gives.
        let notch = Account::offline("Notch").unwrap();
        assert_eq!(notch.uuid, "b50ad385829d3141a2167e7d7539ba7f");
        for name in ["ab", "José", "has space", "seventeen_letters"] {
            assert!(
                matches!(Account::offline(name), Err(AccountError::Name)),
                "{name}"
            );
        }
    }

    #[test]
    fn the_account_in_use_stays_when_another_goes() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("accounts.json");
        let mut accounts = Accounts::open(&path).unwrap();
        assert!(accounts.used().is_none());
        for name in ["one", "two", "three"] {
            accounts.add(Account::offline(name).unwrap()).unwrap();
        }
        let again = accounts.add(Account::offline("two").unwrap());
        assert!(matches!(again, Err(AccountError::Taken)));

        let [one, two, three] = [0, 1, 2].map(|at| accounts.all()[at].uuid.clone());
        accounts.choose(&two).unwrap();
        accounts.remove(&one).unwrap();
        assert_eq!(accounts.used().unwrap().name, "two");
        accounts.remove(&two).unwrap();
        assert_eq!(Accounts::open(&path).unwrap().used().unwrap().name, "three");
        accounts.remove(&three).unwrap();
        assert!(accounts.used().is_none());
    }
}
