//! kubers' releases on GitHub, and whether they are genuine.

use std::fs;
use std::path::{Path, PathBuf};

use kubers_net::{Download, Net, NetError, Progress};
use minisign_verify::{PublicKey, Signature};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::UpdateError;

/// Lists the SHA-256 of each file of a release, as `sha256sum` writes it.
const SUMS: &str = "SHA256SUMS";
/// Made by `packaging/sign-release.sh`, away from GitHub.
const SIGNATURE: &str = "SHA256SUMS.minisig";
/// The public half of the release key.
const KEY: &str = include_str!("../release.pub");

/// A release whose checksums were signed by kubers' release key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// Its version.
    pub version: Version,
    /// Its page, for getting it by hand.
    pub page: String,
    files: Vec<File>,
    sums: String,
}

/// A release as GitHub tells it, which may not be believed yet.
#[derive(Debug, Deserialize)]
struct Listed {
    tag_name: String,
    html_url: String,
    assets: Vec<File>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct File {
    name: String,
    size: u64,
    #[serde(rename = "browser_download_url")]
    url: String,
}

impl Release {
    pub(crate) fn latest(net: &Net) -> Result<Option<Self>, UpdateError> {
        let repository = env!("CARGO_PKG_REPOSITORY").trim_start_matches("https://github.com/");
        let url = format!("https://api.github.com/repos/{repository}/releases/latest");
        let listed: Listed = match net.json(&url, &[("Accept", "application/vnd.github+json")]) {
            Err(error) if NetError::is_missing(&error) => return Ok(None),
            listed => listed?,
        };
        let text = |name: &str| -> Result<String, UpdateError> {
            let bytes = net.bytes(&find(&listed.assets, name)?.url, &[])?;
            Ok(String::from_utf8_lossy(&bytes).into_owned())
        };
        let (sums, signature) = (text(SUMS)?, text(SIGNATURE)?);
        Self::believe(listed, sums, &signature, KEY).map(Some)
    }

    /// Makes sure that the checksums were signed with a key, for this version.
    /// Otherwise an old release could be passed off as a new one.
    fn believe(
        listed: Listed,
        sums: String,
        signature: &str,
        key: &str,
    ) -> Result<Self, UpdateError> {
        let version = listed.tag_name.trim_start_matches('v');
        let version =
            Version::parse(version).map_err(|_| UpdateError::NoVersion(listed.tag_name.clone()))?;
        let signature = Signature::decode(signature)?;
        PublicKey::decode(key)?.verify(sums.as_bytes(), &signature, false)?;
        let signed_for = signature.trusted_comment();
        if signed_for != format!("kubers {version}") {
            return Err(UpdateError::SignedFor(signed_for.to_owned()));
        }
        Ok(Self {
            version,
            page: listed.html_url,
            files: listed.assets,
            sums,
        })
    }

    /// Whether it has a file whose name has this end.
    pub(crate) fn has(&self, end: &str) -> bool {
        find(&self.files, end).is_ok()
    }

    /// Gets the file whose name has this end into a folder.
    pub(crate) fn download(
        &self,
        net: &Net,
        end: &str,
        folder: &Path,
        progress: &Progress,
    ) -> Result<PathBuf, UpdateError> {
        let file = find(&self.files, end)?;
        // GitHub names the files, and this one goes into a folder of ours.
        let name = Path::new(&file.name).file_name();
        let path = folder.join(name.ok_or_else(|| UpdateError::Missing(end.to_owned()))?);
        net.fetch(
            vec![Download {
                url: file.url.clone(),
                path: path.clone(),
                sha1: None,
                size: Some(file.size),
            }],
            progress,
        )?;
        if let Err(error) = self.check(&file.name, &fs::read(&path)?) {
            fs::remove_file(&path)?;
            return Err(error);
        }
        Ok(path)
    }

    fn check(&self, name: &str, bytes: &[u8]) -> Result<(), UpdateError> {
        let own = format!("{:x}", Sha256::digest(bytes));
        let is_listed = self.sums.lines().any(|line| {
            line.split_once(char::is_whitespace)
                // A star marks files that were read as bytes.
                .is_some_and(|(sum, file)| {
                    sum == own && file.trim_start_matches([' ', '*']) == name
                })
        });
        is_listed
            .then_some(())
            .ok_or_else(|| UpdateError::Changed(name.to_owned()))
    }
}

fn find<'a>(files: &'a [File], end: &str) -> Result<&'a File, UpdateError> {
    let mut files = files.iter();
    files
        .find(|file| file.name.ends_with(end))
        .ok_or_else(|| UpdateError::Missing(end.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A key that was made for these tests alone, and what it signed.
    const TEST_KEY: &str = "untrusted comment: minisign public key EDD0B33F623E1A7B\nRWR7Gj5iP7PQ7QAxSrPkFm2rjLlbMdTYrrR4wDQ0SkwpxCDEMzl4hegF\n";
    const SIGNED: &str = "untrusted comment: signature from minisign secret key\nRUR7Gj5iP7PQ7eMQsAavXWEGj6FXUOL6chDnxRI1JBEBOS/1KH1NCUqMpqw2mCyQfRMlwvokNtxD4fys8c2G+n60LytbVzGo1A0=\ntrusted comment: kubers 9.9.9\niXsXk/4Z9ylkM63cQ3x9p7A3Fmplv4fp38pc5rgOmGDA6iqedoOJ4gcTRpW8DtVB2YJ4UUaTz6Z3s/S0W8tjBw==\n";
    const SUMS: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  \
                        kubers_9.9.9_amd64.deb\n";

    fn believe(tag: &str, sums: &str, key: &str) -> Result<Release, UpdateError> {
        let listed = Listed {
            tag_name: tag.into(),
            html_url: "https://example.org".into(),
            assets: Vec::new(),
        };
        Release::believe(listed, sums.into(), SIGNED, key)
    }

    #[test]
    fn only_what_was_signed_for_this_version_is_believed() {
        let release = believe("v9.9.9", SUMS, TEST_KEY).unwrap();
        assert_eq!(release.version, Version::new(9, 9, 9));
        let changed = SUMS.replace("ba78", "ba79");
        let changed = believe("v9.9.9", &changed, TEST_KEY);
        assert!(matches!(changed, Err(UpdateError::Unsigned(_))));
        let renamed = believe("v9.9.10", SUMS, TEST_KEY);
        assert!(matches!(renamed, Err(UpdateError::SignedFor(_))));
        // The key that is built in did not sign this.
        let other = believe("v9.9.9", SUMS, KEY);
        assert!(matches!(other, Err(UpdateError::Unsigned(_))));
    }

    #[test]
    fn a_file_has_to_be_the_one_that_was_listed() {
        let release = believe("v9.9.9", SUMS, TEST_KEY).unwrap();
        assert!(release.check("kubers_9.9.9_amd64.deb", b"abc").is_ok());
        assert!(release.check("kubers_9.9.9_amd64.deb", b"abd").is_err());
        assert!(release.check("kubers_9.9.9_arm64.deb", b"abc").is_err());
    }

    #[test]
    fn the_install_script_has_the_same_key() {
        let script = include_str!("../../../packaging/linux/install.sh");
        let key = KEY.lines().nth(1).unwrap();
        assert!(script.contains(&format!("key={key}\n")));
    }
}
