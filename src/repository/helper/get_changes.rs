use git2::{Repository, StatusOptions};

/// How many files have uncommitted changes, including new ones. `None` for a bare repository.
pub fn get_changes(repository: &Repository) -> Option<usize> {
    let mut options = StatusOptions::new();
    // By default this would also save refreshed file times to the index of every listed repository.
    options.include_untracked(true).recurse_untracked_dirs(true).update_index(false);
    // A renamed file is one change, as for `git status`.
    options.renames_head_to_index(true);
    repository.statuses(Some(&mut options)).map(|files| files.len()).ok()
}
