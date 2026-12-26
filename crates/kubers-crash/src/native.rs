//! Crashes outside Java, which the JVM itself describes in a
//! `hs_err_pid<number>.log`.

use kubers_core::{Crash, Finding};

/// How the files of the common graphics drivers start.
const GRAPHICS: [&str; 13] = [
    "amdvlk",
    "atidxx",
    "atio",
    "ig9icd",
    "igxelpicd",
    "libegl",
    "libgallium",
    "libgl",
    "libnvidia",
    "libvulkan",
    "nvoglv",
    "nvwgf",
    "radeonsi",
];

/// Explains the JVM's own error log.
#[must_use]
pub fn explain_native(log: &str) -> Crash {
    if log.contains("insufficient memory for the Java Runtime Environment") {
        return Crash {
            findings: vec![Finding::NoSystemMemory],
            technical: None,
        };
    }
    let mut lines = log.lines().map(|line| line.trim_start_matches('#').trim());
    let frame = lines
        .by_ref()
        .find(|line| *line == "Problematic frame:")
        .and_then(|_| lines.next());
    // `C  [libnvidia-glcore.so.580+0x1234]  symbol`: C stands for native code.
    let library = frame
        .filter(|frame| frame.starts_with('C'))
        .and_then(|frame| frame.split_once('[')?.1.split(['+', ']']).next());
    Crash {
        findings: library
            .map(|library| Finding::Native {
                library: library.to_owned(),
                is_graphics: GRAPHICS
                    .iter()
                    .any(|driver| library.to_lowercase().starts_with(driver)),
            })
            .into_iter()
            .collect(),
        technical: frame.map(str::to_owned),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_library_at_fault_is_named() {
        let log = "#\n#  SIGSEGV (0xb) at pc=0x0\n#\n# Problematic frame:\n\
                   # C  [libnvidia-glcore.so.580.178+0xe5a1]  gl::draw\n#\n";
        let Finding::Native {
            library,
            is_graphics,
        } = &explain_native(log).findings[0]
        else {
            panic!()
        };
        assert_eq!(
            (library.as_str(), *is_graphics),
            ("libnvidia-glcore.so.580.178", true)
        );
    }

    #[test]
    fn a_crash_inside_the_jvm_accuses_nobody() {
        let crash = explain_native("# Problematic frame:\n# V  [libjvm.so+0x1]  Foo::bar\n");
        assert!(crash.findings.is_empty());
        assert!(crash.technical.is_some());
    }
}
