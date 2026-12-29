//! Builds the parts of kubers that run inside the game, which have to be
//! Java, into jars that its crates carry. Used by their build scripts only.

use std::env;
use std::error::Error;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

/// What a build script stops with.
pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// The path of a library kept in the repository's `vendor` folder, which the
/// build then depends on.
#[must_use]
pub fn vendored(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../vendor")
        .join(name);
    emit(&format!("rerun-if-changed={}", path.display()));
    path
}

/// The Java compiler, and what it is to compile against.
#[derive(Debug)]
pub struct Compiler<'a> {
    /// The oldest Java that has to load the classes.
    pub release: &'a str,
    /// Jars and folders with the classes that the sources use.
    pub class_path: &'a [PathBuf],
    /// Whether to let nothing suspicious through, as fits our own code.
    pub strict: bool,
}

impl Compiler<'_> {
    /// Compiles sources into a folder of classes, which they can use too.
    ///
    /// # Errors
    ///
    /// Fails when there is no JDK, or it refuses the sources.
    pub fn compile(&self, sources: &[PathBuf], classes: &Path) -> Result<()> {
        emit("rerun-if-env-changed=JAVA_HOME");
        let javac = env::var_os("JAVA_HOME")
            .map_or_else(|| "javac".into(), |home| Path::new(&home).join("bin/javac"));
        let class_path = [classes]
            .into_iter()
            .chain(self.class_path.iter().map(PathBuf::as_path));
        let lints: &[&str] = if self.strict {
            // Libraries mention annotations that they do not bring.
            &["-Xlint:all,-options,-classfile", "-Werror"]
        } else {
            &["-Xlint:none", "-nowarn"]
        };
        // Windows takes no command as long as the names of all sources are.
        let list = classes.with_extension("sources");
        fs::write(&list, argument_file(sources))?;
        let mut from_list = OsString::from("@");
        from_list.push(&list);
        let status = Command::new(javac)
            .args(lints)
            .args(["-encoding", "UTF-8", "--release", self.release, "-d"])
            .arg(classes)
            .arg("-cp")
            .arg(env::join_paths(class_path)?)
            .arg(from_list)
            .status()
            .map_err(|error| format!("building kubers needs a JDK, 21 or newer: {error}"))?;
        if !status.success() {
            return Err("javac failed; building kubers needs a JDK, 21 or newer".into());
        }
        Ok(())
    }
}

/// Lists files the way that Java's tools read arguments from a file.
fn argument_file(files: &[PathBuf]) -> String {
    let quoted = files.iter().map(|file| {
        let file = file.to_string_lossy().replace('\\', "\\\\");
        format!("\"{file}\"\n")
    });
    quoted.collect()
}

/// Compiles the outlines of the game, of `NeoForge` and of Fabric's API into a
/// folder in the build's own, for what runs inside the game to be compiled
/// against.
///
/// # Errors
///
/// Fails like [`Compiler::compile`].
pub fn game_outlines(out: &Path) -> Result<PathBuf> {
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("stubs");
    emit(&format!("rerun-if-changed={}", sources.display()));
    let classes = classes_folder(out, "stubs")?;
    let compiler = Compiler {
        release: "21",
        class_path: &[vendored("asm-9.11.jar"), vendored("asm-tree-9.11.jar")],
        strict: false,
    };
    compiler.compile(&files_under(&sources, "java")?, &classes)?;
    Ok(classes)
}

/// The sources that several crates put in their jars, which need ASM's tree.
/// Their classes are in the package `kubers.sides`.
///
/// # Errors
///
/// Fails when they cannot be read.
pub fn shared_sources() -> io::Result<Vec<PathBuf>> {
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("shared");
    emit(&format!("rerun-if-changed={}", sources.display()));
    files_under(&sources, "java")
}

/// Gives an empty folder for classes in the build's own.
///
/// # Errors
///
/// Fails when it cannot be made.
pub fn classes_folder(out: &Path, name: &str) -> io::Result<PathBuf> {
    let folder = out.join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder)?;
    }
    fs::create_dir_all(&folder)?;
    Ok(folder)
}

/// The files with an extension right inside a folder.
///
/// # Errors
///
/// Fails when the folder cannot be read.
pub fn files_in(folder: &Path, extension: &str) -> io::Result<Vec<PathBuf>> {
    let mut files = all_in(folder)?;
    files.retain(|path| path.extension().is_some_and(|found| found == extension));
    Ok(files)
}

/// The files with an extension anywhere under a folder.
///
/// # Errors
///
/// Fails when a folder cannot be read.
pub fn files_under(folder: &Path, extension: &str) -> io::Result<Vec<PathBuf>> {
    let mut files = files_in(folder, extension)?;
    for path in all_in(folder)? {
        if path.is_dir() {
            files.extend(files_under(&path, extension)?);
        }
    }
    Ok(files)
}

fn all_in(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut paths = fs::read_dir(folder)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<io::Result<Vec<_>>>()?;
    // The same sources have to give the same jar.
    paths.sort();
    Ok(paths)
}

/// A jar being written.
#[derive(Debug)]
pub struct Jar {
    zip: ZipWriter<File>,
}

impl Jar {
    /// Starts a jar.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be written.
    pub fn create(path: &Path) -> Result<Self> {
        Ok(Self {
            zip: ZipWriter::new(File::create(path)?),
        })
    }

    /// Adds a file.
    ///
    /// # Errors
    ///
    /// Fails when the jar has it already or cannot be written.
    pub fn add(&mut self, name: &str, bytes: &[u8]) -> Result<()> {
        self.zip.start_file(name, SimpleFileOptions::default())?;
        self.zip.write_all(bytes)?;
        Ok(())
    }

    /// Adds classes, by their files in the folder they were compiled to.
    ///
    /// # Errors
    ///
    /// Fails when one is outside the folder, or like [`Jar::add`].
    pub fn add_classes(&mut self, folder: &Path, classes: &[PathBuf]) -> Result<()> {
        for class in classes {
            let name = class.strip_prefix(folder)?.to_string_lossy();
            self.add(&name.replace('\\', "/"), &fs::read(class)?)?;
        }
        Ok(())
    }

    /// Adds the classes of another jar, with whatever lies among them. What
    /// describes that jar as a whole means nothing in this one.
    ///
    /// # Errors
    ///
    /// Fails when the other jar cannot be read, or like [`Jar::add`].
    pub fn add_library(&mut self, path: &Path) -> Result<()> {
        let mut library = ZipArchive::new(File::open(path)?)?;
        for index in 0..library.len() {
            let file = library.by_index_raw(index)?;
            let is_packaged = file.name()?.contains('/') && !file.name()?.starts_with("META-INF/");
            if is_packaged && !file.is_dir() {
                self.zip.raw_copy_file(file)?;
            }
        }
        Ok(())
    }

    /// Finishes the jar.
    ///
    /// # Errors
    ///
    /// Fails when it cannot be written.
    pub fn finish(self) -> Result<()> {
        self.zip.finish()?;
        Ok(())
    }
}

/// Tells Cargo something, as only a build script can.
#[expect(clippy::print_stdout, reason = "how build scripts talk to Cargo")]
fn emit(instruction: &str) {
    println!("cargo::{instruction}");
}
