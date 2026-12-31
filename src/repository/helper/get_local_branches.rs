use git2::{BranchType, Repository};

/// The names of all local branches, whether they are checked out or not.
pub fn get_local_branches(repository: &Repository) -> Vec<String> {
    let branches = repository.branches(Some(BranchType::Local)).into_iter().flatten().flatten();
    branches
        .filter_map(|(branch, _)| branch.get().shorthand().map(String::from).ok())
        .collect()
}
