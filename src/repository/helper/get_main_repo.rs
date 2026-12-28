use git2::Repository;
use std::path::PathBuf;

/// Where the main working tree of a linked one is, or its bare repository. `None` for others.
pub fn get_main_repo(repository: &Repository) -> Option<PathBuf> {
    if !repository.is_worktree() {
        return None;
    }
    let common = repository.commondir();
    let common = common.canonicalize().unwrap_or_else(|_| common.to_path_buf());
    let is_inside = common.file_name().is_some_and(|name| name == ".git");
    if is_inside { common.parent().map(Into::into) } else { Some(common) }
}
