use crate::contract::Stop;
use crate::style::reason;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf, absolute};

/// Absolute path and bytes of the script, or why it cannot be read.
pub fn read_script(path: &Path) -> Result<(PathBuf, Vec<u8>), Stop> {
    absolute(path)
        .and_then(|full| fs::read(&full).map(|bytes| (full, bytes)))
        .map_err(|e| unreadable(path, e))
}

/// Absolute path of a script the shell will read, or why it cannot be read.
pub fn find_script(path: &Path) -> Result<PathBuf, Stop> {
    let check = |full: PathBuf| {
        let kind = fs::metadata(&full)?;
        if kind.is_dir() {
            return Err(io::ErrorKind::IsADirectory.into());
        }
        // A pipe, as in `gitter script <(...)`, can be read only once: leave it to the shell.
        if kind.is_file() {
            File::open(&full)?;
        }
        Ok(full)
    };
    absolute(path).and_then(check).map_err(|e| unreadable(path, e))
}

fn unreadable(path: &Path, error: io::Error) -> Stop {
    Stop::failed(format!("cannot read script {}: {}", path.display(), reason(&error)))
}
