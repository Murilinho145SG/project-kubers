use std::env;
use std::ffi::OsString;
use std::path::PathBuf;

/// Finds the files the command gives Java that are not there. Java skips
/// them without a word, and the game then fails in ways that tell nothing.
pub(crate) fn missing_files(command: &[OsString]) -> Vec<PathBuf> {
    let is_flag = |argument: &OsString| {
        ["-cp", "-classpath", "--class-path"]
            .iter()
            .any(|flag| argument == flag)
    };
    let Some(classpath) = command
        .iter()
        .position(is_flag)
        .and_then(|index| command.get(index + 1))
    else {
        return Vec::new();
    };
    env::split_paths(classpath)
        // `folder/*` stands for every jar in the folder.
        .filter(|path| !path.as_os_str().is_empty() && !path.ends_with("*") && !path.exists())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_files_that_are_not_there_are_listed() {
        let classpath = env::join_paths(["/", "/no/such.jar", "/no/folder/*"]).unwrap();
        let command = ["java".into(), "-cp".into(), classpath, "Main".into()];
        assert_eq!(missing_files(&command), [PathBuf::from("/no/such.jar")]);
        assert!(missing_files(&["java".into(), "-cp".into()]).is_empty());
    }
}
