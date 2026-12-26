//! What the game's command says of Java, and adding to it.

use std::ffi::{OsStr, OsString};
use std::path::Path;

/// Adds options for Java to the game's command. One that does not run Java
/// by name is left as it is.
#[must_use]
pub fn add_options(command: &[OsString], options: &[OsString]) -> Vec<OsString> {
    let mut command = command.to_vec();
    if let Some(java) = position(&command) {
        command.splice(java + 1..=java, options.iter().cloned());
    }
    command
}

/// The Java that the game's command runs, if it does so by name.
#[must_use]
pub fn java(command: &[OsString]) -> Option<&OsStr> {
    position(command).map(|java| command[java].as_os_str())
}

/// The class path that the game's command gives Java.
#[must_use]
pub fn class_path(command: &[OsString]) -> Option<&OsStr> {
    let flag = command.iter().position(|argument| {
        ["-cp", "-classpath", "--class-path"]
            .iter()
            .any(|flag| argument == flag)
    })?;
    command.get(flag + 1).map(OsString::as_os_str)
}

/// Another wrapper may come before Java.
fn position(command: &[OsString]) -> Option<usize> {
    command.iter().position(|argument| is_java(argument))
}

fn is_java(argument: &OsStr) -> bool {
    let name = Path::new(argument).file_name().and_then(OsStr::to_str);
    matches!(name, Some("java" | "java.exe" | "javaw.exe"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_go_right_after_java() {
        let command = ["gamescope", "--", "/jdk/bin/java", "-cp", "a.jar", "Main"];
        let command = command.map(OsString::from);
        let added = add_options(&command, &["-Da=b".into(), "-Dc=d".into()]);
        assert_eq!(added[3..5], ["-Da=b", "-Dc=d"]);
        assert_eq!((&added[..3], &added[5..]), (&command[..3], &command[3..]));
        assert_eq!(java(&command), Some(OsStr::new("/jdk/bin/java")));
        assert_eq!(class_path(&command), Some(OsStr::new("a.jar")));
    }

    #[test]
    fn other_commands_are_left_alone() {
        let command = ["sh", "-c", "exit"].map(OsString::from);
        assert_eq!(add_options(&command, &["-Da=b".into()]), command);
        assert_eq!((java(&command), class_path(&command)), (None, None));
    }
}
