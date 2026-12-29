//! What code outside `cli` returns as an error, for commands that can only stop because of it.

use crate::cli::gitter::RepoArgs;
use crate::directory::find_repo_dirs::{find_repo_dirs, open_directory};
use crate::failed::{LastFailed, last_failed};
use crate::print_error;
use crate::repository::filter_repositories::{Filter, check_filter};
use crate::repository::sort::{check_sort, sort_names};
use crate::style::{show_controls, tip};
use std::path::{Path, PathBuf};
use std::process::exit;

/// Absolute path of the working directory.
pub fn directory_or_exit(repo: &RepoArgs) -> PathBuf {
    open_directory(&repo.directory).unwrap_or_else(|problem| {
        print_error!("{problem}");
        exit(1);
    })
}

/// The repositories below `base`, without those that `.gitterignore` leaves out.
pub fn repo_dirs_or_exit(repo: &RepoArgs, base: &Path) -> Vec<PathBuf> {
    find_repo_dirs(base, repo.max_depth, repo.worktrees).unwrap_or_else(|problem| {
        print_error!("{problem}");
        exit(1);
    })
}

/// Of the repositories found at `base`, those in which the last command failed. If that is not
/// known, the command must not run everywhere.
pub fn last_failed_or_exit(found: Vec<PathBuf>, base: &Path) -> LastFailed {
    match last_failed(found, base) {
        Ok(Some(failed)) => return failed,
        Ok(None) => {
            let tip = tip("--failed is for the repositories in which the last command failed");
            print_error!("no failed command is known in {}{tip}", base.display());
        }
        Err(problem) => {
            print_error!("{problem}");
        }
    }
    exit(1);
}

/// The filter of `--filter`, if there is one.
pub fn filter_or_exit(repo: &RepoArgs) -> Option<Filter> {
    let text = repo.filter.as_deref()?;
    let filter = check_filter(text).unwrap_or_else(|problem| {
        // Falling back to "no filter" would run commands in every repository.
        let advice = if text.trim().is_empty() {
            "leave out --filter to select every repository"
        } else {
            "see `gitter help filters`"
        };
        print_error!("invalid filter: {}{}", show_controls(&problem), tip(advice));
        exit(2);
    });
    Some(filter)
}

/// The template for the value of `--sort`, which may be one of the short names.
pub fn sort_or_exit(repo: &RepoArgs) -> &str {
    check_sort(&repo.sort).unwrap_or_else(|problem| {
        let names = sort_names().collect::<Vec<_>>().join(", ");
        let tip = tip(&format!("use a template such as `{{_name_}}`, or one of {names}"));
        print_error!("invalid sort order: {}{tip}", show_controls(problem));
        exit(2);
    })
}
