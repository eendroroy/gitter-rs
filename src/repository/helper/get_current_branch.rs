use crate::repository::helper::DETACHED;
use git2::Repository;

/// Name of the checked-out branch; `None` when HEAD is detached or has no commits yet.
pub fn get_branch_name(repository: &Repository) -> Option<String> {
    if repository.head_detached().unwrap_or(true) {
        return None;
    }

    repository.head().ok().and_then(|h| h.shorthand().map(String::from).ok())
}

/// Branch name for display, with `DETACHED` standing in when there is none.
pub fn get_current_branch(repository: &Repository) -> String {
    get_branch_name(repository).unwrap_or_else(|| DETACHED.to_string())
}
