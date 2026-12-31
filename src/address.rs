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

/// Where the page of the repository probably is, as on most servers: the same host and path. Without a
/// password, and `None` for an address that is not on a server.
pub fn web_page(url: &str) -> Option<String> {
    if may_hide_password(url) {
        return None;
    }
    let url = without_password(url);
    // Git also knows `<helper>::<address>`.
    let address = url.rsplit_once("::").filter(|(_, rest)| rest.contains("://"));
    let address = address.map_or(url.as_str(), |(_, address)| address);
    let (scheme, host, path) = match address.split_once("://") {
        Some((scheme, rest)) => {
            let scheme = scheme.to_ascii_lowercase();
            let (host, path) = rest.split_at(end_of_host(rest));
            match scheme.as_str() {
                "http" | "https" => (scheme, host, path),
                // Their port is not the one of the page.
                "ssh" | "git" | "git+ssh" | "ssh+git" => {
                    ("https".to_string(), without_port(host), path)
                }
                _ => return None,
            }
        }
        // `git@host:path`, but not a path with a `:`, nor one with a drive, such as `C:/api`.
        None => {
            let (host, path) = address.split_once(':')?;
            let is_helper = path.starts_with(':'); // `ext::<command>`
            if is_helper || host.contains(['/', '\\', '[']) || host.len() < 2 {
                return None;
            }
            ("https".to_string(), host, path)
        }
    };
    let host = host.rsplit_once('@').map_or(host, |(_, host)| host);
    let path = path.split(['?', '#']).next()?.trim_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let is_complete = !host.is_empty() && !path.is_empty();
    is_complete.then(|| format!("{scheme}://{host}/{path}"))
}

fn without_port(host: &str) -> &str {
    let port = |text: &str| text.chars().all(|c| c.is_ascii_digit());
    match host.rsplit_once(':') {
        Some((name, text)) if port(text) => name,
        _ => host,
    }
}

/// Whether nobody can tell if the address has a password with a `/` that is not encoded, or a port and
/// a path with an `@`. `without_password` then takes it for the path.
pub fn may_hide_password(url: &str) -> bool {
    let Some((_, rest)) = url.split_once("://") else {
        return false;
    };
    let (host, path) = rest.split_at(end_of_host(rest));
    path.contains('@') && host.contains(':') && !host.ends_with(']')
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
    use super::{may_hide_password, web_page, without_password};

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

    #[test]
    fn a_page_is_on_the_same_host() {
        for (url, expected) in [
            ("git@github.com:team/api.git", "https://github.com/team/api"),
            ("example.com:api", "https://example.com/api"),
            ("ssh://git@git.example.com:2222/team/api.git", "https://git.example.com/team/api"),
            ("ssh://git:secret@[::1]:22/api.git/", "https://[::1]/api"),
            ("git://example.com/api.git", "https://example.com/api"),
            ("https://user:token@example.com:8443/a/b.git", "https://example.com:8443/a/b"),
            ("HTTP://token@example.com/api", "http://example.com/api"),
            ("https://example.com/~a@b/x.git?c=d", "https://example.com/~a@b/x"),
            ("helper::https://token@host/x", "https://host/x"),
        ] {
            assert_eq!(web_page(url).as_deref(), Some(expected), "{url}");
        }
        for url in [
            "",
            "/srv/git/api.git",
            "../api",
            "./a:b/c",
            "C:/git/api.git",
            r"C:\git\api.git",
            "file:///srv/git/api.git",
            "ext::sh -c x",
            "https://example.com",
            "https://example.com/",
            "git@example.com:",
            // Nobody can tell whether this is a password or a port and a path.
            "https://user:12/ab@host/x.git",
        ] {
            assert_eq!(web_page(url), None, "{url}");
        }
    }

    #[test]
    fn a_password_that_looks_like_a_path_is_noticed() {
        for url in [
            "https://user:12/ab@host/x.git",
            "https://user:p@ss/word@host/x.git",
            "https://host:8080/a@b",
        ] {
            assert!(may_hide_password(url), "{url}");
        }
        for url in [
            "https://user:p%40ss%2Fword@host/x.git",
            "https://user:sec/ret@host/x.git",
            "https://host:8080/a%40b",
            "https://host/~a@b/x",
            "https://[::1]/a@b",
            "ssh://git@host/a@b",
            "git@host:a@b.git",
            "file:///srv/a:b@c",
        ] {
            assert!(!may_hide_password(url), "{url}");
        }
    }
}
