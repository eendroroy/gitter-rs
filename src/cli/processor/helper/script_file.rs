use crate::print_error;
use std::fs;
use std::path::{Path, PathBuf, absolute};

/// Absolute path and bytes of the script; exits with a message when it cannot be read.
pub fn read_script(path: &Path) -> (PathBuf, Vec<u8>) {
    match absolute(path).and_then(|full| fs::read(&full).map(|bytes| (full, bytes))) {
        Ok(script) => script,
        Err(e) => {
            print_error!("Unable to read script {}: {}", path.display(), e);
            std::process::exit(1);
        }
    }
}
