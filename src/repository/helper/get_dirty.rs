use git2::{Repository, StatusOptions};

pub fn get_dirty(repository: &Repository) -> bool {
    let mut options = StatusOptions::new();
    // By default this would also save refreshed file times to the index of every listed repository.
    options.include_untracked(true).recurse_untracked_dirs(true).update_index(false);
    repository.statuses(Some(&mut options)).is_ok_and(|s| !s.is_empty())
}
