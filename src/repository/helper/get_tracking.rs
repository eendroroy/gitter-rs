use git2::{Branch, Repository};

/// What the current branch follows. Everything is empty if it has no upstream.
#[derive(Default)]
pub struct Tracking {
    pub upstream: String,
    pub ahead: String,
    pub behind: String,
    /// The name of an upstream that is configured, but does not exist: usually one that was
    /// deleted after a merge.
    pub gone: String,
}

pub fn get_tracking(repository: &Repository) -> Tracking {
    let Ok(head) = repository.head() else {
        return Tracking::default();
    };
    if !head.is_branch() {
        return Tracking::default();
    }
    let gone = || {
        let name = repository.branch_upstream_name(head.name().ok()?).ok()?;
        let name = name.as_str().ok()?;
        Some(name.trim_start_matches("refs/remotes/").to_string())
    };
    let gone = gone().unwrap_or_default();
    let branch = Branch::wrap(head);
    let Ok(upstream) = branch.upstream() else {
        return Tracking { gone, ..Default::default() };
    };
    let counts = branch
        .get()
        .target()
        .zip(upstream.get().target())
        .and_then(|(local, remote)| repository.graph_ahead_behind(local, remote).ok());
    let (ahead, behind) = counts
        .map(|(ahead, behind)| (ahead.to_string(), behind.to_string()))
        .unwrap_or_default();

    Tracking {
        upstream: upstream.name().unwrap_or("").to_string(),
        ahead,
        behind,
        gone: String::new(),
    }
}
