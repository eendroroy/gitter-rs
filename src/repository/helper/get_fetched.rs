use git2::Repository;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// When something was last fetched, in seconds since 1970. `None` if nobody can tell: Git has no
/// such time for a new clone, and a fetch that fails removes the one before.
///
/// Each linked worktree has a time of its own, but they all share what was fetched.
pub fn get_fetched(repository: &Repository) -> Option<i64> {
    let common = repository.commondir();
    let worktrees = fs::read_dir(common.join("worktrees")).into_iter().flatten().flatten();
    let directories = worktrees.map(|worktree| worktree.path()).chain([PathBuf::from(common)]);
    directories.filter_map(|directory| fetched_in(&directory)).max()
}

fn fetched_in(directory: &Path) -> Option<i64> {
    let file = fs::metadata(directory.join("FETCH_HEAD")).ok()?;
    // Git empties it first, and only fills it if the fetch succeeds.
    let time = file.modified().ok().filter(|_| file.len() > 0)?;
    time.duration_since(UNIX_EPOCH).ok()?.as_secs().try_into().ok()
}
