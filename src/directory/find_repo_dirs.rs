use crate::IGNORE_FILE;
use crate::directory::ignore::{ignore_rules, is_ignored};
use crate::repository::open::open_if_there;
use crate::style::reason;
use ignore::gitignore::Gitignore;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Whether `path` is the `.git` directory of a repository, or a bare repository.
pub fn is_git_dir(path: &Path) -> bool {
    path.join("HEAD").is_file() && path.join("config").is_file() && path.join("objects").is_dir()
}

/// Absolute path of the working directory, or why it cannot be opened.
pub fn open_directory(path: &Path) -> Result<PathBuf, String> {
    fs::canonicalize(path)
        .map_err(|e| format!("cannot open directory {}: {}", path.display(), reason(&e)))
}

/// Whether `file` is the `.git` file of a linked worktree. Those of submodules lead to `modules`.
/// One whose repository is gone or moved cannot be used, and does not count.
fn is_worktree_file(file: &Path) -> bool {
    let read = || {
        let text = fs::read_to_string(file).ok()?;
        let git_dir = file.parent()?.join(text.strip_prefix("gitdir:")?.trim());
        let is_linked = git_dir.parent()?.file_name()? == "worktrees";
        Some(
            is_linked
                && git_dir.join("HEAD").is_file()
                && !matches!(open_if_there(file.parent()?), Ok(None)),
        )
    };
    read().unwrap_or(false)
}

/// Linked worktrees are found only if `worktrees` is set. Returns an error if a `.gitterignore`
/// file cannot be used.
pub fn find_repo_dirs(
    target_path: &Path,
    depth: usize,
    worktrees: bool,
) -> Result<Vec<PathBuf>, String> {
    let mut repositories: Vec<PathBuf> = vec![];
    // The `.gitterignore` files of the directories above the current one, with their depths.
    let mut rules: Vec<(usize, Gitignore)> = Vec::new();

    // One more than asked for, to see the `.git` of repositories at the last level.
    let mut it = WalkDir::new(target_path).max_depth(depth + 1).into_iter();

    while let Some(entry_result) = it.next() {
        let entry = match entry_result {
            Ok(e) => e,
            Err(_) => continue,
        };

        let current_entry_path = entry.path();
        let current_entry_depth = entry.depth();

        while rules.last().is_some_and(|(depth, _)| current_entry_depth <= *depth) {
            rules.pop();
        }

        // Patterns such as `.*` are not meant for the `.git` directory of a repository, which would
        // no longer be found.
        if entry.file_type().is_dir() && entry.file_name() != ".git" {
            if is_ignored(current_entry_path, rules.iter().map(|(_, rules)| rules)) {
                it.skip_current_dir();
                continue;
            }
            if let Some(found) = ignore_rules(current_entry_path, IGNORE_FILE)? {
                rules.push((current_entry_depth, found));
            }
        }

        if worktrees
            && entry.file_type().is_file()
            && entry.file_name() == ".git"
            && is_worktree_file(current_entry_path)
        {
            repositories.extend(current_entry_path.parent().map(Path::to_path_buf));
            continue;
        }

        // A bare repository has no `.git` below it, so the last level is too deep for it.
        let is_too_deep = entry.file_name() != ".git" && current_entry_depth > depth;
        if entry.file_type().is_dir() && !is_too_deep && is_git_dir(current_entry_path) {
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

    Ok(repositories)
}
