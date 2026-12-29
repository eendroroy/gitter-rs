use crate::style::show_controls;
use git2::{Error, ErrorCode, Repository};
use std::path::Path;

/// Opens the repository at `path`. The error completes a sentence that starts with its path.
///
/// It can fail for a repository that is there: its configuration is damaged, or it has an extension
/// that libgit2 does not know. Git may still be able to use the latter.
pub fn open(path: &Path) -> Result<Repository, String> {
    open_as_git(path).map_err(|e| cannot_open(&e))
}

/// `open`, or `None` if there is no repository at `path`.
pub fn open_if_there(path: &Path) -> Result<Option<Repository>, String> {
    match open_as_git(path) {
        Ok(repository) => Ok(Some(repository)),
        Err(e) if e.code() == ErrorCode::NotFound => Ok(None),
        Err(e) => Err(cannot_open(&e)),
    }
}

/// If nothing says whether a repository is bare, libgit2 takes the directory around it for its working
/// tree, with all that is next to it. Git goes by the name, as here.
fn open_as_git(path: &Path) -> Result<Repository, Error> {
    let repository = Repository::open(path)?;
    let is_named_git = repository.path().file_name().is_some_and(|name| name == ".git");
    if is_named_git || repository.is_bare() || repository.is_worktree() {
        return Ok(repository);
    }
    let config = repository.config()?;
    let is_set = |name| config.get_entry(name).is_ok();
    if is_set("core.bare") || is_set("core.worktree") {
        return Ok(repository);
    }
    Repository::open_bare(repository.path())
}

/// The message can contain text from the configuration of the repository.
fn cannot_open(error: &Error) -> String {
    format!("cannot be opened: {}", show_controls(error.message()))
}
