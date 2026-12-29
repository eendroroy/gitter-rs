use crate::style::show_controls;
use git2::{ErrorCode, Repository};
use std::path::Path;

/// Opens the repository at `path`. The error completes a sentence that starts with its path.
///
/// It can fail for a repository that is there: its configuration is damaged, or it has an extension
/// that libgit2 does not know. Git may still be able to use the latter.
pub fn open(path: &Path) -> Result<Repository, String> {
    Repository::open(path).map_err(|e| cannot_open(&e))
}

/// `open`, or `None` if there is no repository at `path`.
pub fn open_if_there(path: &Path) -> Result<Option<Repository>, String> {
    match Repository::open(path) {
        Ok(repository) => Ok(Some(repository)),
        Err(e) if e.code() == ErrorCode::NotFound => Ok(None),
        Err(e) => Err(cannot_open(&e)),
    }
}

/// The message can contain text from the configuration of the repository.
fn cannot_open(error: &git2::Error) -> String {
    format!("cannot be opened: {}", show_controls(error.message()))
}
