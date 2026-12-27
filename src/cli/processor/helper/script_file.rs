use crate::print_error;
use crate::style::reason;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf, absolute};

/// Absolute path and bytes of the script; exits with a message when it cannot be read.
pub fn read_script(path: &Path) -> (PathBuf, Vec<u8>) {
    absolute(path)
        .and_then(|full| fs::read(&full).map(|bytes| (full, bytes)))
        .unwrap_or_else(|e| unreadable(path, e))
}

/// Absolute path of a script the shell will read; exits with a message when it cannot be read.
pub fn find_script(path: &Path) -> PathBuf {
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
    absolute(path).and_then(check).unwrap_or_else(|e| unreadable(path, e))
}

fn unreadable(path: &Path, error: io::Error) -> ! {
    print_error!("cannot read script {}: {}", path.display(), reason(&error));
    std::process::exit(1);
}
