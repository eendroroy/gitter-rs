use git2::Repository;

#[derive(Debug, Default, Clone)]
pub struct Remote {
    pub name: String,
    pub fetch_url: String,
    pub push_url: String,
}

/// Every remote, sorted by name. Remotes git cannot look up, e.g. by an invalid name, are left out.
pub fn get_remotes(repository: &Repository) -> Vec<Remote> {
    let Ok(names) = repository.remotes() else {
        return Vec::new();
    };
    names
        .iter()
        .filter_map(|name| {
            let name = name.ok().flatten()?;
            let remote = repository.find_remote(name).ok()?;
            let fetch_url = remote.url().unwrap_or("");
            let push_url = remote.pushurl().ok().flatten().unwrap_or(fetch_url);
            Some(Remote {
                name: name.trim().to_string(),
                fetch_url: fetch_url.to_string(),
                push_url: push_url.to_string(),
            })
        })
        .collect()
}

// (name, url, push_url) of the first remote
pub fn get_remote(repository: &Repository) -> (String, String, String) {
    let first = get_remotes(repository).into_iter().next().unwrap_or_default();
    (first.name, first.fetch_url, first.push_url)
}
