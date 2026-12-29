//! Remembers where the last command in a workspace failed, for `--failed`.
//!
//! The files are in the directory of the user, as nothing must be written into the workspace.

use crate::config::user_directory;
use crate::directory::find_repo_dirs::open_directory;
use crate::repository::repositories::shown_path;
use crate::style::{reason, tip};
use crate::{print_error, print_warn};
use anstream::eprintln;
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize)]
struct Failed {
    /// Only for people who look into the file, as its name is a hash.
    workspace: String,
    /// Seconds since 1970.
    time: i64,
    /// Absolute paths of the repositories in which the command failed or was skipped. As text, since
    /// JSON has no other: characters that are not valid are replaced.
    repos: BTreeSet<String>,
}

/// The file for the workspace at `base`, or `None` without a home directory.
fn file(base: &Path) -> Option<PathBuf> {
    let directory = user_directory("XDG_STATE_HOME", ".local/state", "LOCALAPPDATA")?;
    let path = base.as_os_str().as_encoded_bytes();
    let name = git2::Oid::hash_object(git2::ObjectType::Blob, path).ok()?;
    Some(directory.join("failed").join(format!("{name}.json")))
}

fn load(base: &Path) -> Result<Option<Failed>, String> {
    let Some(file) = file(base) else {
        return Ok(None);
    };
    let wrong = |problem: String| format!("cannot read {}: {problem}", file.display());
    match fs::read(&file) {
        Ok(content) => serde_json::from_slice(&content).map(Some).map_err(|e| wrong(e.to_string())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(wrong(reason(&e))),
    }
}

/// Of the repositories found at `base`, those in which the last command failed. Exits with a message
/// if that is not known, as the command must not run everywhere then.
pub fn only_failed(found: Vec<PathBuf>, base: &Path) -> Vec<PathBuf> {
    let failed = load(base).unwrap_or_else(|e| {
        print_error!("{e}");
        std::process::exit(1);
    });
    let Some(failed) = failed else {
        let tip = tip("--failed is for the repositories in which the last command failed");
        print_error!("no failed command is known in {}{tip}", base.display());
        std::process::exit(1);
    };
    let time = DateTime::from_timestamp(failed.time, 0)
        .unwrap_or_default()
        .with_timezone(&Local);
    eprintln!("Only where a command failed on {}.", time.format("%Y-%m-%d at %H:%M"));
    let shown: BTreeSet<_> = found.iter().map(|repo| repo.to_string_lossy()).collect();
    for repo in failed.repos.iter().filter(|repo| !shown.contains(repo.as_str())) {
        let repo = Path::new(repo);
        let path = repo.strip_prefix(base).unwrap_or(repo);
        print_warn!("{} was not found", shown_path(&path.to_string_lossy()));
    }
    found
        .into_iter()
        .filter(|repo| failed.repos.contains(&*repo.to_string_lossy()))
        .collect()
}

/// Saves where a command failed or was skipped, out of the repositories that it was for. With
/// `--failed`, what failed before and was left out this time, by a filter, still counts.
pub fn save(directory: &Path, only_failed: bool, results: impl Iterator<Item = (PathBuf, bool)>) {
    let base = open_directory(directory);
    let Some(file) = file(&base) else { return };
    let before = if only_failed { load(&base).ok().flatten() } else { None };
    let mut repos = before.map(|failed| failed.repos).unwrap_or_default();
    repos.retain(|repo| Path::new(repo).exists() || repo.contains(char::REPLACEMENT_CHARACTER));
    let mut any = false;
    for (repo, succeeded) in results {
        any = true;
        let repo = repo.to_string_lossy().into_owned();
        if succeeded {
            repos.remove(&repo);
        } else {
            repos.insert(repo);
        }
    }
    if !any {
        return; // nothing was run
    }
    let result = if repos.is_empty() {
        match fs::remove_file(&file) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    } else {
        let failed = Failed {
            workspace: base.display().to_string(),
            time: Local::now().timestamp(),
            repos,
        };
        write(&file, &failed)
    };
    if let Err(e) = result {
        print_warn!("cannot save for --failed: {}: {}", file.display(), reason(&e));
    }
}

fn write(file: &Path, failed: &Failed) -> io::Result<()> {
    if let Some(directory) = file.parent() {
        fs::create_dir_all(directory)?;
    }
    // In one step, so that another gitter never reads half of it.
    let new = file.with_extension(format!("{}.new", std::process::id()));
    fs::write(&new, serde_json::to_vec_pretty(failed)?)?;
    fs::rename(new, file)
}
