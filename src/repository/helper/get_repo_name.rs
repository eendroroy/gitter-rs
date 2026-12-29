use std::path::Path;

/// The name of its directory. Only `/` has none.
pub fn get_repo_name(path: &Path) -> String {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_the_name_of_the_directory() {
        assert_eq!(get_repo_name(Path::new("/ws/api")), "api");
        assert_eq!(get_repo_name(Path::new("/")), "/");
    }
}
