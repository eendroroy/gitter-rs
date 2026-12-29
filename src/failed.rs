//! Remembers where the last command in a workspace failed, for `--failed`.
//!
//! The files are in the directory of the user, as nothing must be written into the workspace.

use crate::config::user_directory;
use crate::style::reason;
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

/// The repositories in which the last command failed.
pub struct LastFailed {
    pub repos: Vec<PathBuf>,
    pub time: DateTime<Local>,
    /// Those that are no longer found, relative to the workspace.
    pub missing: Vec<String>,
}

/// Of the repositories found at `base`, those in which the last command failed, or `None` if no
/// failed command is known.
pub fn last_failed(found: Vec<PathBuf>, base: &Path) -> Result<Option<LastFailed>, String> {
    let Some(failed) = load(base)? else {
        return Ok(None);
    };
    let known: BTreeSet<_> = found.iter().map(|repo| repo.to_string_lossy()).collect();
    let missing = failed.repos.iter().filter(|repo| !known.contains(repo.as_str()));
    let missing = missing.map(|repo| {
        let repo = Path::new(repo);
        repo.strip_prefix(base).unwrap_or(repo).to_string_lossy().into_owned()
    });
    Ok(Some(LastFailed {
        missing: missing.collect(),
        time: DateTime::from_timestamp(failed.time, 0)
            .unwrap_or_default()
            .with_timezone(&Local),
        repos: found
            .into_iter()
            .filter(|repo| failed.repos.contains(&*repo.to_string_lossy()))
            .collect(),
    }))
}

/// Saves where a command at `base` failed or was skipped, out of the repositories that it was for.
/// With `--failed`, what failed before and was left out this time, by a filter, still counts.
pub fn save(
    base: &Path,
    only_failed: bool,
    results: impl Iterator<Item = (PathBuf, bool)>,
) -> Result<(), String> {
    let Some(file) = file(base) else { return Ok(()) };
    let before = if only_failed { load(base).ok().flatten() } else { None };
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
        return Ok(()); // nothing was run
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
    result.map_err(|e| format!("cannot save for --failed: {}: {}", file.display(), reason(&e)))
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
