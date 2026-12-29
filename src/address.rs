//! The address of a remote, without what only its owner may know.

/// The address as it is saved and shown. For `http` and `https`, all before the `@` is left out, as
/// tokens often stand where the name does. Others, such as `ssh`, need the name and lose only the
/// password. Commands and filters get the real address.
pub fn without_password(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else {
        return url.to_string(); // a path, or `git@host:path`, which cannot have one
    };
    let (host, path) = rest.split_at(end_of_host(rest));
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

/// Where the path starts in an address without its scheme. A password can have a `/`, `?` or `#` that
/// is not encoded. Git cannot use such an address, but it can be saved and shown.
fn end_of_host(rest: &str) -> usize {
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (host, path) = rest.split_at(end);
    let Some(at) = path.rfind('@') else {
        return end;
    };
    // An address in brackets has colons too: `[::1]`.
    let has_no_port = !host.contains('@')
        && !host.ends_with(']')
        && host
            .rsplit_once(':')
            .is_some_and(|(_, port)| !port.chars().all(|c| c.is_ascii_digit()));
    if !has_no_port && !path.starts_with(['?', '#']) {
        return end;
    }
    let host = end + at;
    rest[host..].find(['/', '?', '#']).map_or(rest.len(), |end| host + end)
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
            // Not encoded, as they should be.
            ("https://user:sec?ret@host/x.git", "https://host/x.git"),
            ("https://user:sec#ret@host/x.git", "https://host/x.git"),
            ("https://user:sec/ret@host/x.git", "https://host/x.git"),
            ("https://user:s/e?c@ret@host:80/x", "https://host:80/x"),
            ("https://user:12?ret@host", "https://host"),
            ("https://tok?en@host/x.git", "https://host/x.git"),
            ("ssh://git:sec/ret@host/x", "ssh://git@host/x"),
        ] {
            assert_eq!(without_password(url), expected);
        }
        for same in [
            "https://host/x.git",
            "https://host/~a@b/x:y@z",
            "https://host:8080/~a@b/x",
            "https://[::1]/a@b",
            "https://[::1]:80/a@b",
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
