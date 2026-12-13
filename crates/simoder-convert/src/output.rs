//! Writing reports without touching a SimCity installation.
//!
//! The report path is resolved before writing: its parent directory is canonicalized, so
//! symlinks, junctions and `..` segments are followed to the real location, and an existing target
//! is resolved too. Any location inside an install (a directory holding `SimCity.exe` or
//! `SimCity/SimCity.exe`) is refused. The bytes go to a temporary file in the same directory,
//! which is then renamed over the target. A rename replaces the directory entry itself, so a
//! symlink or hardlink at the target path is replaced, never written through.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Why a report could not be written.
#[derive(Debug, thiserror::Error)]
pub enum OutputError {
    /// The resolved target lies inside a SimCity installation.
    #[error("refusing to write into a SimCity installation: {0}")]
    InsideGameInstall(PathBuf),
    /// The path has no file name.
    #[error("not a file path: {0}")]
    NotAFile(PathBuf),
    /// The parent directory cannot be resolved, or writing failed.
    #[error("cannot write {path}: {source}")]
    Io {
        /// The path being written.
        path: PathBuf,
        /// Underlying error.
        source: io::Error,
    },
}

/// @summary Whether `path` resolves to a location inside a SimCity installation.
/// @param path Report path; its parent directory must exist.
/// @return `Ok(true)` when the canonical parent, or the canonical existing target, has an
/// ancestor directory holding `SimCity.exe` or `SimCity/SimCity.exe`.
pub fn is_inside_game_install(path: &Path) -> Result<bool, OutputError> {
    let (parent, _) = resolve(path)?;
    if has_install_ancestor(&parent) {
        return Ok(true);
    }
    // An existing target may itself be a link into an install.
    Ok(fs::canonicalize(path)
        .ok()
        .and_then(|target| target.parent().map(has_install_ancestor))
        .unwrap_or(false))
}

/// @summary Write `bytes` to `path` unless it resolves into a SimCity installation.
/// @param path Report path; its parent directory must exist.
/// @param bytes File contents.
/// @return `Ok(())` once the file is in place.
pub fn write_report_file(path: &Path, bytes: &[u8]) -> Result<(), OutputError> {
    if is_inside_game_install(path)? {
        return Err(OutputError::InsideGameInstall(path.to_path_buf()));
    }
    let (parent, name) = resolve(path)?;
    let temp = parent.join(format!(
        ".{}.{}.tmp",
        name.to_string_lossy(),
        std::process::id()
    ));
    let io_err = |source| OutputError::Io {
        path: path.to_path_buf(),
        source,
    };
    fs::write(&temp, bytes).map_err(io_err)?;
    fs::rename(&temp, parent.join(name)).map_err(|e| {
        let _ = fs::remove_file(&temp);
        io_err(e)
    })
}

/// @summary Canonical parent directory and file name of `path`.
/// @param path A file path, relative or absolute.
/// @return The resolved parent and the file name.
fn resolve(path: &Path) -> Result<(PathBuf, std::ffi::OsString), OutputError> {
    let name = path
        .file_name()
        .ok_or_else(|| OutputError::NotAFile(path.to_path_buf()))?
        .to_owned();
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    let parent = fs::canonicalize(parent).map_err(|source| OutputError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    Ok((parent, name))
}

/// @summary Whether `dir` or one of its ancestors holds a SimCity executable.
/// @param dir A canonical directory.
/// @return True inside an installation.
fn has_install_ancestor(dir: &Path) -> bool {
    dir.ancestors()
        .any(|d| d.join("SimCity.exe").is_file() || d.join("SimCity").join("SimCity.exe").is_file())
}
