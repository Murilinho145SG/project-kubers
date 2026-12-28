//! The wrapper command: the setting by which a launcher has kubers run the
//! game. Players may have a wrapper of their own there, which stays.

use std::path::Path;

/// Puts kubers in front of a wrapper command, which may be empty.
pub(crate) fn with_kubers(program: &Path, rest: &str) -> String {
    let command = format!("{} run -- {rest}", quote(program));
    command.trim_end().to_owned()
}

/// What a wrapper command is without kubers, or `None` when kubers is not in
/// it.
pub(crate) fn without_kubers(command: &str) -> Option<&str> {
    let words = split(command);
    let (program, _) = words.first()?;
    // Windows' paths are not taken apart on other systems.
    let name = program.rsplit(['/', '\\']).next()?;
    let is_kubers = ["kubers", "kubers.exe"].contains(&name);
    let runs = words.get(1).is_some_and(|(word, _)| word == "run");
    if !is_kubers || !runs {
        return None;
    }
    let end = words.iter().find(|(word, _)| word == "--")?.1;
    Some(command[end..].trim())
}

/// Launchers take both kinds of quotes. Inside them a backslash may escape,
/// but Windows takes slashes as well.
fn quote(program: &Path) -> String {
    let mut program = program.to_string_lossy().into_owned();
    if cfg!(windows) {
        program = program.replace('\\', "/");
    }
    if program.contains('\'') {
        format!("\"{}\"", program.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        format!("'{}'", program.replace('\\', "\\\\"))
    }
}

/// Splits a command the way the launchers do, each word with where it ends.
fn split(command: &str) -> Vec<(String, usize)> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quote = None;
    let mut characters = command.char_indices().peekable();
    while let Some((at, character)) = characters.next() {
        match quote {
            Some(open) => match characters.peek() {
                Some(&(_, next)) if character == '\\' && (next == open || next == '\\') => {
                    word.push(next);
                    characters.next();
                }
                _ if character == open => quote = None,
                _ => word.push(character),
            },
            None if character.is_whitespace() => {
                if !word.is_empty() {
                    words.push((std::mem::take(&mut word), at));
                }
            }
            None if character == '"' || character == '\'' => quote = Some(character),
            None => word.push(character),
        }
    }
    if !word.is_empty() {
        words.push((word, command.len()));
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kubers_goes_around_what_was_there() {
        for program in ["/a/kubers", "/José's \"PC\"/kubers", "/a b/\\c/kubers"] {
            for rest in ["", "gamemoderun", "env A='b  c' mangohud --"] {
                let command = with_kubers(Path::new(program), rest);
                assert_eq!(split(&command)[0].0, program);
                assert_eq!(without_kubers(&command), Some(rest), "{command}");
            }
        }
    }

    #[test]
    fn kubers_is_known_wherever_it_is() {
        let known = |command| without_kubers(command).is_some();
        assert!(known("/repo/target/release/kubers run --lang pt --"));
        assert!(known("\"C:\\Program Files\\kubers.exe\" run --"));
        assert!(!known("gamemoderun"));
        assert!(!known("/a/kubers-old run --"));
        assert!(!known("/a/kubers check"));
        assert!(!known(""));
    }
}
