use git2::{Mailmap, Repository};
use std::collections::HashSet;

/// Authors of the commits in the current branch, told apart by email. A `.mailmap` joins the
/// addresses of one person, as it does for git.
pub fn get_contributor_count(repository: &Repository) -> usize {
    let Ok(mut walk) = repository.revwalk() else {
        return 0;
    };
    if walk.push_head().is_err() {
        return 0;
    }
    let mailmap = repository.mailmap().or_else(|_| Mailmap::new()).ok();
    let mut authors = HashSet::new();
    for commit in walk.flatten().filter_map(|id| repository.find_commit(id).ok()) {
        let author = mailmap.as_ref().and_then(|map| commit.author_with_mailmap(map).ok());
        let author = author.unwrap_or_else(|| commit.author().to_owned());
        let key = if author.email_bytes().is_empty() {
            author.name_bytes()
        } else {
            author.email_bytes()
        };
        authors.insert(key.to_ascii_lowercase());
    }
    authors.len()
}
