use git2::{Oid, Repository};

/// Name of the default branch, without its remote. Empty if it is not known. Like all of Git but
/// `fetch`, this only knows what was fetched last.
pub fn get_default_branch(repository: &Repository) -> String {
    let find = || {
        let remotes = repository.remotes().ok()?;
        let remotes: Vec<&str> = remotes.iter().flatten().collect();
        // Not `head()`, which fails without commits.
        let head = repository.find_reference("HEAD").ok()?;
        let current = head.symbolic_target().ok().flatten().unwrap_or_default();
        let remote = remote_of(repository, current, &remotes)?;
        let (name, _) = default_branch(repository, &remote)?;
        Some(name.strip_prefix(&format!("{remote}/"))?.to_string())
    };
    find().unwrap_or_default()
}

/// The remote that the branch follows, or else the usual one.
pub fn remote_of(repository: &Repository, branch: &str, remotes: &[&str]) -> Option<String> {
    let own = repository.branch_upstream_remote(branch).ok();
    let own = own.as_ref().and_then(|name| name.as_str().ok());
    let usual = || match remotes {
        [only] => Some(*only),
        _ => remotes.iter().copied().find(|name| *name == "origin"),
    };
    own.filter(|name| remotes.contains(name)).or_else(usual).map(str::to_string)
}

/// The default branch of the remote, such as `origin/main`, and its commit.
pub fn default_branch(repository: &Repository, remote: &str) -> Option<(String, Oid)> {
    let head = repository.find_reference(&format!("refs/remotes/{remote}/HEAD")).ok()?;
    let default = head.resolve().ok()?;
    let name = default.name().ok()?.strip_prefix("refs/remotes/")?.to_string();
    Some((name, default.target()?))
}
