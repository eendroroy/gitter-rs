//! The address of a remote, without what only its owner may know.

/// The address as it is saved and shown. For `http` and `https`, all before the `@` is left out, as
/// tokens often stand where the name does. Others, such as `ssh`, need the name and lose only the
/// password. Commands and filters get the real address.
pub fn without_password(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else {
        return url.to_string(); // a path, or `git@host:path`, which cannot have one
    };
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (host, path) = rest.split_at(end);
    // The last one, as a password can have an `@` too.
    let Some((user, host)) = host.rsplit_once('@') else {
        return url.to_string();
    };
    // Git also knows `<helper>::<address>`.
    let protocol = scheme.rsplit("::").next().unwrap_or(scheme).to_ascii_lowercase();
    let name = user.split_once(':').map_or(user, |(name, _)| name);
    if ["http", "https"].contains(&protocol.as_str()) || name.is_empty() {
        format!("{scheme}://{host}{path}")
    } else {
        format!("{scheme}://{name}@{host}{path}")
    }
}

#[cfg(test)]
mod tests {
    use super::without_password;

    #[test]
    fn only_secrets_are_left_out() {
        for (url, expected) in [
            ("https://user:secret@host/x.git", "https://host/x.git"),
            ("https://token@host/x.git", "https://host/x.git"),
            ("HTTP://user:secret@host:8080/x", "HTTP://host:8080/x"),
            ("https://user:se@cret@host/x", "https://host/x"),
            ("https://user:secret@host", "https://host"),
            ("https://user:secret@host?a=b", "https://host?a=b"),
            ("ssh://git:secret@host:22/x", "ssh://git@host:22/x"),
            ("ssh://:secret@host/x", "ssh://host/x"),
            ("helper::https://token@host/x", "helper::https://host/x"),
        ] {
            assert_eq!(without_password(url), expected);
        }
        for same in [
            "https://host/x.git",
            "https://host/~a@b/x:y@z",
            "ssh://git@host/x",
            "git@host:x.git",
            "../a@b/x",
            "/srv/a:b@c",
            "file:///srv/a:b@c",
            "",
        ] {
            assert_eq!(without_password(same), same);
        }
    }
}
