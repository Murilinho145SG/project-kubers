//! Makes the game load faster, from inside the game.
//!
//! What runs in there is a Java agent, in this crate's `java` folder. It
//! edits a few of the game's methods as they are loaded: some to stop
//! repeating work, others to spread it over worker threads.

use std::ffi::{OsStr, OsString};
use std::io::{self, Write};
use std::path::Path;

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

    /// Adds the agent to the command that runs the game. A command that
    /// does not run Java by name is left as it is.
    #[must_use]
    pub fn add_to(&self, command: &[OsString]) -> Vec<OsString> {
        let mut command = command.to_vec();
        // Another wrapper may come before Java.
        if let Some(java) = command.iter().position(|argument| is_java(argument)) {
            let mut agent = OsString::from("-javaagent:");
            agent.push(&self.jar);
            command.insert(java + 1, agent);
        }
        command
    }
}

fn is_java(argument: &OsStr) -> bool {
    let name = Path::new(argument).file_name().and_then(OsStr::to_str);
    matches!(name, Some("java" | "java.exe" | "javaw.exe"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_agent_goes_right_after_java() {
        let boost = Boost::prepare().unwrap();
        let command = ["gamescope", "--", "/jdk/bin/java", "-Xmx4g", "Main"].map(OsString::from);
        let boosted = boost.add_to(&command);
        assert!(boosted[3].to_string_lossy().starts_with("-javaagent:"));
        assert_eq!(
            (&boosted[..3], &boosted[4..]),
            (&command[..3], &command[3..])
        );
    }

    #[test]
    fn other_commands_are_left_alone() {
        let command = ["sh", "-c", "exit"].map(OsString::from);
        assert_eq!(Boost::prepare().unwrap().add_to(&command), command);
    }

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
