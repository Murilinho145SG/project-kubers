//! Makes the game load faster, from inside the game.
//!
//! What runs in there is a Java agent, in this crate's `java` folder. It
//! edits a few of the game's methods as they are loaded: some to stop
//! repeating work, others to spread it over worker threads.

use std::ffi::OsString;
use std::io::{self, Write};

use tempfile::{Builder, TempPath};

const JAR: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/boost.jar"));

/// The agent, ready to go along with a game.
///
/// It lives in a temporary file, so this must outlive the game.
#[derive(Debug)]
pub struct Boost {
    jar: TempPath,
}

impl Boost {
    /// Puts the agent where the game can read it.
    ///
    /// # Errors
    ///
    /// Fails when the temporary file cannot be written.
    pub fn prepare() -> io::Result<Self> {
        let mut file = Builder::new()
            .prefix("kubers-boost-")
            .suffix(".jar")
            .tempfile()?;
        file.write_all(JAR)?;
        Ok(Self {
            jar: file.into_temp_path(),
        })
    }

    /// What Java is to be told to load it.
    #[must_use]
    pub fn options(&self) -> Vec<OsString> {
        let mut agent = OsString::from("-javaagent:");
        agent.push(&self.jar);
        vec![agent]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_java_can_load_the_way_in() {
        let mut jar = zip::ZipArchive::new(io::Cursor::new(JAR)).unwrap();
        let mut class = Vec::new();
        let mut agent = jar.by_name("kubers/boost/Agent.class").unwrap();
        io::Read::read_to_end(&mut agent, &mut class).unwrap();
        // The class file version, which is 52 for Java 8. A newer one would
        // keep a game on an older Java from starting at all.
        assert_eq!(class[6..8], [0, 52]);
    }
}
