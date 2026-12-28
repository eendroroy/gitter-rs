use git2::Repository;

/// How many commits of the local branches, and of a detached `HEAD`, are on no remote-tracking
/// branch. `None` for a bare repository without such branches: a mirror or the remote itself.
pub fn get_unpushed(repository: &Repository) -> Option<usize> {
    let has_tracking = || {
        repository
            .references_glob("refs/remotes/*")
            .is_ok_and(|mut all| all.next().is_some())
    };
    if repository.is_bare() && !has_tracking() {
        return None;
    }
    let mut walk = repository.revwalk().ok()?;
    walk.push_glob("refs/heads/*").ok()?;
    // Fails if there are no commits yet.
    let _ = walk.push_head();
    walk.hide_glob("refs/remotes/*").ok()?;
    Some(walk.flatten().count())
}
