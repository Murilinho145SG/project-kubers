//! Getting things from the internet: small answers, and many files at once,
//! each checked before anything may use it.

use std::collections::VecDeque;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use std::{fs, thread};

use kubers_files::write_whole;
use serde::de::DeserializeOwned;
use sha1::{Digest, Sha1};
use thiserror::Error;
use ureq::Agent;

/// How many files are downloaded side by side.
const AT_ONCE: usize = 12;
/// How often a file is asked for before giving up on it.
const TRIES: usize = 3;
/// More than any file that the game or a mod has.
const LARGEST: u64 = 4 << 30;

/// Something could not be downloaded.
#[derive(Debug, Error)]
pub enum NetError {
    /// The server could not be reached, or refused.
    #[error("cannot download {url}: {source}")]
    Request {
        /// What was asked for.
        url: String,
        /// What went wrong.
        source: Box<ureq::Error>,
    },
    /// What came is not what was asked for.
    #[error("{0} did not come through as it should")]
    Damaged(String),
    /// The answer is not in the expected form.
    #[error("{url} gave an answer that kubers does not understand: {source}")]
    Answer {
        /// What was asked for.
        url: String,
        /// What went wrong.
        source: serde_json::Error,
    },
    /// The file could not be written.
    #[error("cannot write {}: {source}", path.display())]
    Write {
        /// The file.
        path: PathBuf,
        /// What went wrong.
        source: io::Error,
    },
    /// The player called it off.
    #[error("the download was cancelled")]
    Cancelled,
}

impl NetError {
    /// Whether the server does not let this program have what it asked for.
    #[must_use]
    pub fn is_refusal(&self) -> bool {
        matches!(self.status(), Some(401 | 403))
    }

    /// Whether the server does not have what it was asked for.
    #[must_use]
    pub fn is_missing(&self) -> bool {
        self.status() == Some(404)
    }

    /// The number that the server refused with.
    fn status(&self) -> Option<u16> {
        let Self::Request { source, .. } = self else {
            return None;
        };
        match **source {
            ureq::Error::StatusCode(status) => Some(status),
            _ => None,
        }
    }
}

/// A file to download.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Download {
    /// Where it comes from.
    pub url: String,
    /// Where it goes.
    pub path: PathBuf,
    /// Its checksum, if the source tells it.
    pub sha1: Option<String>,
    /// Its size, if the source tells it.
    pub size: Option<u64>,
}

/// How far a set of downloads is, and the way to call it off. Clones are the
/// same one.
#[derive(Debug, Clone, Default)]
pub struct Progress(Arc<Counts>);

#[derive(Debug, Default)]
struct Counts {
    done: AtomicU64,
    total: AtomicU64,
    is_cancelled: AtomicBool,
}

impl Progress {
    /// The part that is there already, from 0 to 1.
    #[must_use]
    #[expect(clippy::cast_precision_loss, reason = "it is only shown as a bar")]
    pub fn part(&self) -> f32 {
        let total = self.0.total.load(Ordering::Relaxed);
        if total == 0 {
            return 0.0;
        }
        self.0.done.load(Ordering::Relaxed) as f32 / total as f32
    }

    /// Calls the downloads off. They stop soon after.
    pub fn cancel(&self) {
        self.0.is_cancelled.store(true, Ordering::Relaxed);
    }

    /// Whether they were called off.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.0.is_cancelled.load(Ordering::Relaxed)
    }

    fn add(&self, bytes: u64) {
        self.0.done.fetch_add(bytes, Ordering::Relaxed);
    }
}

type Response = ureq::http::Response<ureq::Body>;

fn read(url: &str, response: Result<Response, ureq::Error>) -> Result<Vec<u8>, NetError> {
    let failed = |source| NetError::Request {
        url: url.to_owned(),
        source: Box::new(source),
    };
    let mut response = response.map_err(failed)?;
    let body = response.body_mut().with_config().limit(LARGEST);
    body.read_to_vec().map_err(failed)
}

fn understand<T: DeserializeOwned>(url: &str, bytes: &[u8]) -> Result<T, NetError> {
    serde_json::from_slice(bytes).map_err(|source| NetError::Answer {
        url: url.to_owned(),
        source,
    })
}

/// The way to the internet.
#[derive(Debug, Clone)]
pub struct Net(Agent);

impl Default for Net {
    fn default() -> Self {
        let config = Agent::config_builder()
            .user_agent(concat!("kubers/", env!("CARGO_PKG_VERSION")))
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            .build();
        Self(config.into())
    }
}

impl Net {
    /// Asks for an answer in JSON.
    ///
    /// # Errors
    ///
    /// Fails when the server does, or answers something else.
    pub fn json<T: DeserializeOwned>(
        &self,
        url: &str,
        headers: &[(&str, &str)],
    ) -> Result<T, NetError> {
        understand(url, &self.bytes(url, headers)?)
    }

    /// Asks a question in JSON for an answer in JSON.
    ///
    /// # Errors
    ///
    /// Fails when the server does, or answers something else.
    pub fn ask<T: DeserializeOwned>(
        &self,
        url: &str,
        headers: &[(&str, &str)],
        question: &serde_json::Value,
    ) -> Result<T, NetError> {
        let mut request = self.0.post(url).header("content-type", "application/json");
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        understand(url, &read(url, request.send(question.to_string()))?)
    }

    /// Asks for a file, keeping it in memory.
    ///
    /// # Errors
    ///
    /// Fails when the server does.
    pub fn bytes(&self, url: &str, headers: &[(&str, &str)]) -> Result<Vec<u8>, NetError> {
        let mut request = self.0.get(url);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        read(url, request.call())
    }

    /// Downloads the files that are not there yet, several at a time.
    ///
    /// # Errors
    ///
    /// Fails with the first file that does not come, after a few tries. Those
    /// that did stay, so the next time there is less to do.
    pub fn fetch(&self, files: Vec<Download>, progress: &Progress) -> Result<(), NetError> {
        let missing: VecDeque<Download> =
            files.into_iter().filter(|file| !is_there(file)).collect();
        let total: u64 = missing.iter().map(|file| file.size.unwrap_or(1)).sum();
        progress.0.done.store(0, Ordering::Relaxed);
        progress.0.total.store(total, Ordering::Relaxed);
        let queue = Mutex::new(missing);
        let has_failed = AtomicBool::new(false);
        let work = || {
            loop {
                // A worker that panicked leaves the list as good as it was.
                let next = queue
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .pop_front();
                let Some(file) = next else {
                    return Ok(());
                };
                if has_failed.load(Ordering::Relaxed) {
                    return Ok(());
                }
                self.keep(&file, progress)
                    .inspect_err(|_| has_failed.store(true, Ordering::Relaxed))?;
            }
        };
        thread::scope(|scope| {
            let workers: Vec<_> = (0..AT_ONCE).map(|_| scope.spawn(work)).collect();
            let mut results = workers.into_iter().map(|worker| {
                worker
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            });
            results.find(Result::is_err).unwrap_or(Ok(()))
        })
    }

    fn keep(&self, file: &Download, progress: &Progress) -> Result<(), NetError> {
        let mut tries = 1;
        let bytes = loop {
            match self.checked(file, progress) {
                Ok(bytes) => break bytes,
                Err(error) if tries == TRIES || progress.is_cancelled() => return Err(error),
                Err(_) => tries += 1,
            }
        };
        write_whole(&file.path, &bytes).map_err(|source| NetError::Write {
            path: file.path.clone(),
            source,
        })
    }

    fn checked(&self, file: &Download, progress: &Progress) -> Result<Vec<u8>, NetError> {
        let failed = |source| NetError::Request {
            url: file.url.clone(),
            source: Box::new(source),
        };
        let mut response = self.0.get(&file.url).call().map_err(failed)?;
        let mut body = response.body_mut().with_config().limit(LARGEST).reader();
        let mut bytes = Vec::new();
        let mut part = vec![0; 1 << 16];
        let mut counted = 0;
        let result = loop {
            if progress.is_cancelled() {
                break Err(NetError::Cancelled);
            }
            match body.read(&mut part) {
                Ok(0) => break Ok(()),
                Ok(length) => {
                    bytes.extend_from_slice(&part[..length]);
                    if file.size.is_some() {
                        counted += length as u64;
                        progress.add(length as u64);
                    }
                }
                Err(error) => break Err(failed(error.into())),
            }
        };
        let is_right = file
            .sha1
            .as_ref()
            .is_none_or(|sha1| *sha1 == self::sha1(&bytes));
        let result = result.and_then(|()| {
            is_right
                .then_some(())
                .ok_or_else(|| NetError::Damaged(file.url.clone()))
        });
        if result.is_err() {
            // It counts again when it is tried again.
            progress.0.done.fetch_sub(counted, Ordering::Relaxed);
        } else if file.size.is_none() {
            progress.add(1);
        }
        result.map(|()| bytes)
    }
}

/// Whether a file came through before. Its checksum was looked at then, and
/// doing so for thousands of files on each start would take too long.
fn is_there(file: &Download) -> bool {
    fs::metadata(&file.path)
        .is_ok_and(|there| there.is_file() && file.size.is_none_or(|size| size == there.len()))
}

/// The checksum of a file, in the form that [`Download`] has it.
#[must_use]
pub fn sha1(bytes: &[u8]) -> String {
    format!("{:x}", Sha1::digest(bytes))
}

/// Whether a file has a checksum, in the form that [`Download`] has it.
///
/// # Errors
///
/// Fails when the file cannot be read.
pub fn has_sha1(path: &Path, sha1: &str) -> io::Result<bool> {
    Ok(self::sha1(&fs::read(path)?) == sha1)
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::net::TcpListener;

    use super::*;

    /// A server that gives each request the next answer.
    fn server(answers: Vec<&'static str>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        thread::spawn(move || {
            for answer in answers {
                let (mut stream, _) = listener.accept().unwrap();
                let _ = stream.read(&mut [0; 4096]).unwrap();
                let length = answer.len();
                let head = "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length:";
                write!(stream, "{head} {length}\r\n\r\n{answer}").unwrap();
            }
        });
        format!("http://{address}/file")
    }

    fn download(url: String, path: PathBuf) -> Download {
        Download {
            url,
            path,
            sha1: Some(sha1(b"good")),
            size: Some(4),
        }
    }

    #[test]
    fn damaged_files_are_asked_for_again() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("a/b");
        let file = download(server(vec!["evil", "good"]), path.clone());
        let progress = Progress::default();
        Net::default().fetch(vec![file.clone()], &progress).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"good");
        assert!((progress.part() - 1.0).abs() < f32::EPSILON);
        assert!(has_sha1(&path, &sha1(b"good")).unwrap());
        // The server is gone, so this one does not ask.
        Net::default().fetch(vec![file], &progress).unwrap();
    }

    #[test]
    fn a_file_that_stays_damaged_is_never_kept() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("b");
        let file = download(server(vec!["evil"; TRIES]), path.clone());
        let result = Net::default().fetch(vec![file], &Progress::default());
        assert!(matches!(result, Err(NetError::Damaged(_))));
        assert!(!path.exists());
    }

    #[test]
    fn downloads_can_be_called_off() {
        let folder = tempfile::tempdir().unwrap();
        let progress = Progress::default();
        progress.cancel();
        let file = download(server(vec!["good"]), folder.path().join("c"));
        let result = Net::default().fetch(vec![file], &progress);
        assert!(matches!(result, Err(NetError::Cancelled)));
    }
}
