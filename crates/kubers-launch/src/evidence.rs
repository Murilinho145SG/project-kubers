use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

const REPORTS_FOLDER: &str = "crash-reports";

/// Tells the files a crash leaves from those that were already there.
pub(crate) struct Evidence {
    game_folder: PathBuf,
    old_reports: HashSet<PathBuf>,
}

impl Evidence {
    pub(crate) fn before(game_folder: PathBuf) -> Self {
        Self {
            old_reports: reports(&game_folder).collect(),
            game_folder,
        }
    }

    pub(crate) fn new_report(&self) -> Option<PathBuf> {
        newest(reports(&self.game_folder).filter(|report| !self.old_reports.contains(report)))
    }

    pub(crate) fn native_log(&self, process: u32) -> Option<PathBuf> {
        let log = self.game_folder.join(format!("hs_err_pid{process}.log"));
        log.is_file().then_some(log)
    }
}

/// Finds the latest crash report in a game's folder.
#[must_use]
pub fn newest_report(game_folder: &Path) -> Option<PathBuf> {
    newest(reports(game_folder))
}

/// A folder that cannot be read holds no report we could use either.
fn reports(game_folder: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(game_folder.join(REPORTS_FOLDER))
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "txt"))
}

fn newest(reports: impl Iterator<Item = PathBuf>) -> Option<PathBuf> {
    reports.max_by_key(|report| fs::metadata(report).and_then(|data| data.modified()).ok())
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;

    #[test]
    fn only_reports_written_since_count() {
        let folder = TempDir::new().unwrap();
        let reports = folder.path().join(REPORTS_FOLDER);
        fs::create_dir(&reports).unwrap();
        fs::write(reports.join("crash-old.txt"), "").unwrap();

        let evidence = Evidence::before(folder.path().to_owned());
        assert_eq!(evidence.new_report(), None);
        fs::write(reports.join("crash-new.txt"), "").unwrap();
        assert_eq!(evidence.new_report(), Some(reports.join("crash-new.txt")));
        assert!(newest_report(folder.path()).is_some());
    }
}
