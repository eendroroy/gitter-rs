use git2::Repository;
use std::sync::LazyLock;
use tokei::{Config, Languages};

static CONFIG: LazyLock<Config> = LazyLock::new(Config::from_config_files);

/// The languages in the working tree with their lines of code, most lines first. Empty lines and
/// comments do not count, nor do ignored files. A bare repository has no files to count.
pub fn get_languages(repository: &Repository) -> Vec<(String, usize)> {
    let Some(root) = repository.workdir() else {
        return Vec::new();
    };
    let mut languages = Languages::new();
    languages.get_statistics(&[root], &[], &CONFIG);

    let mut lines: Vec<_> = languages
        .iter()
        .filter(|(_, stats)| stats.code > 0)
        .map(|(language, stats)| (language.to_string(), stats.code))
        .collect();
    lines.sort_by_key(|(_, code)| *code);
    lines.reverse();
    lines
}
