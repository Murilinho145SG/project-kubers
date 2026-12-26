//! Adding Java agents to the game's command.

use std::ffi::{OsStr, OsString};
use std::path::Path;

/// Adds an agent, given as Java takes it: its jar, then `=` and its argument
/// if it has one. A command that does not run Java by name is left as it is.
#[must_use]
pub fn add_agent(command: &[OsString], agent: &OsStr) -> Vec<OsString> {
    let mut command = command.to_vec();
    // Another wrapper may come before Java.
    if let Some(java) = command.iter().position(|argument| is_java(argument)) {
        let mut option = OsString::from("-javaagent:");
        option.push(agent);
        command.insert(java + 1, option);
    }
    command
}

fn is_java(argument: &OsStr) -> bool {
    let name = Path::new(argument).file_name().and_then(OsStr::to_str);
    matches!(name, Some("java" | "java.exe" | "javaw.exe"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_agent_goes_right_after_java() {
        let command = ["gamescope", "--", "/jdk/bin/java", "-Xmx4g", "Main"].map(OsString::from);
        let added = add_agent(&command, OsStr::new("a.jar=b"));
        assert_eq!(added[3], "-javaagent:a.jar=b");
        assert_eq!((&added[..3], &added[4..]), (&command[..3], &command[3..]));
    }

    #[test]
    fn other_commands_are_left_alone() {
        let command = ["sh", "-c", "exit"].map(OsString::from);
        assert_eq!(add_agent(&command, OsStr::new("a.jar")), command);
    }
}
