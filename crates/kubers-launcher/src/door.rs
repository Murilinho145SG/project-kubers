//! Finding the launcher that is open already. Without a window it is easily
//! forgotten, and two at once would change the same files.

use std::path::Path;

use crate::stay::Asks;

/// Tells a launcher that is open to show itself. If there is none, this one
/// will listen from now on, and `true` is given.
#[cfg(target_os = "linux")]
pub(crate) fn enter(folder: &Path, asks: Asks) -> bool {
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::{fs, thread};

    use crate::stay::Ask;

    let door = folder.join("launcher.sock");
    if UnixStream::connect(&door).is_ok() {
        return false;
    }
    // One that nobody answers at was left behind. If there can be no new one,
    // the launcher works all the same, but is not found by the next.
    let _ = fs::create_dir_all(folder);
    let _ = fs::remove_file(&door);
    if let Ok(listener) = UnixListener::bind(&door) {
        thread::spawn(move || {
            for _ in listener.incoming().flatten() {
                asks.ask(Ask::Open);
            }
        });
    }
    true
}

/// Elsewhere the launcher ends with its window, so there is none to be found.
#[cfg(not(target_os = "linux"))]
pub(crate) fn enter(_: &Path, _: Asks) -> bool {
    true
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::sync::mpsc::channel;
    use std::time::Duration;

    use super::*;
    use crate::jobs::Wake;
    use crate::stay::Ask;

    #[test]
    fn the_second_launcher_calls_the_first() {
        let folder = tempfile::tempdir().unwrap();
        let (send, heard) = channel();
        let asks = Asks::new(send, Wake::default());
        assert!(enter(folder.path(), asks.clone()));
        assert!(!enter(folder.path(), asks));
        let ask = heard.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(matches!(ask, Ask::Open));
    }
}
