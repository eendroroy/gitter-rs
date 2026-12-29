use std::path::Path;

/// The directories between `base_path` and the repository at `path`, with a `/` at the end, and how
/// many they are.
pub fn get_relative_path(path: &Path, base_path: &Path) -> (String, usize) {
    // Nothing is between a directory and itself.
    let between = path.parent().and_then(|parent| parent.strip_prefix(base_path).ok());
    // Names need not be valid UTF-8 on Linux.
    let mut result = between.unwrap_or(Path::new("")).to_string_lossy().into_owned();

    let nesting = if !result.is_empty() { result.trim().split('/').count() } else { 0 };

    if !result.is_empty() && !result.ends_with('/') {
        result.push('/');
    }

    (result, nesting)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_has_the_directories_between_and_their_number() {
        let relative = |path: &str| get_relative_path(Path::new(path), Path::new("/ws"));
        assert_eq!(relative("/ws"), (String::new(), 0));
        assert_eq!(relative("/ws/api"), (String::new(), 0));
        assert_eq!(relative("/ws/libs/api"), ("libs/".to_string(), 1));
        assert_eq!(relative("/ws/libs/core/api"), ("libs/core/".to_string(), 2));
    }

    /// Linux allows such names, macOS does not.
    #[cfg(unix)]
    #[test]
    fn it_takes_names_that_are_not_valid_text() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let path = Path::new("/ws").join(OsStr::from_bytes(b"caf\xe9")).join("api");
        assert_eq!(get_relative_path(&path, Path::new("/ws")), ("caf\u{fffd}/".to_string(), 1));
    }
}
