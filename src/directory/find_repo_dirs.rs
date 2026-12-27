use crate::directory::ignore::{IgnoreRule, ignore_patterns, is_ignored};
use crate::style::reason;
use crate::{IGNORE_FILE, print_error};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Whether `path` is the `.git` directory of a repository, or a bare repository.
pub fn is_git_dir(path: &Path) -> bool {
    path.join("HEAD").is_file() && path.join("config").is_file() && path.join("objects").is_dir()
}

/// Absolute path of the working directory; exits with a message when it cannot be opened.
pub fn open_directory(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|e| {
        print_error!("cannot open directory {}: {}", path.display(), reason(&e));
        std::process::exit(1);
    })
}

pub fn find_repo_dirs(target_path: &Path, depth: usize) -> Vec<PathBuf> {
    let mut repositories: Vec<PathBuf> = vec![];
    let mut active_ignore_rules_stack: Vec<(usize, Vec<IgnoreRule>)> = Vec::new();

    let mut it = WalkDir::new(target_path).max_depth(depth + 1).into_iter();

    while let Some(entry_result) = it.next() {
        let entry = match entry_result {
            Ok(e) => e,
            Err(_) => continue,
        };

        let current_entry_path = entry.path();
        let current_entry_depth = entry.depth();

        while let Some((rule_depth, _)) = active_ignore_rules_stack.last() {
            if current_entry_depth <= *rule_depth {
                active_ignore_rules_stack.pop();
            } else {
                break;
            }
        }

        if entry.file_type().is_dir() {
            let gitterignore_path = current_entry_path.join(IGNORE_FILE);
            if gitterignore_path.exists() {
                let rules = ignore_patterns(&gitterignore_path.to_string_lossy());
                if !rules.is_empty() {
                    active_ignore_rules_stack.push((current_entry_depth, rules));
                }
            }
        }

        if entry.file_type().is_dir()
            && !active_ignore_rules_stack.is_empty()
            && active_ignore_rules_stack
                .iter()
                .any(|(_, rules)| is_ignored(current_entry_path, rules))
        {
            it.skip_current_dir();
            continue;
        }

        if entry.file_type().is_dir() && is_git_dir(current_entry_path) {
            let repo_path = if entry.file_name() == ".git" {
                current_entry_path.parent().unwrap_or(current_entry_path)
            } else {
                current_entry_path
            };

            repositories.push(repo_path.to_path_buf());
            it.skip_current_dir();
            continue;
        }
    }

    repositories
}
