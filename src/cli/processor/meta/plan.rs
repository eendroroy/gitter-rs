use crate::STYLE;
use crate::cli::processor::helper::command;
use crate::directory::find_repo_dirs::is_git_dir;
use crate::meta::Metadata;
use colored::Colorize;
use std::fmt::{Display, Formatter};
use std::path::Path;

/// A step a meta command intends to perform. Commands build a list of actions,
/// print them, and only then (unless `--dry-run`) apply them.
pub enum Action {
    Record(Metadata),
    Forget(Metadata),
    Clone { url: String, dir: String },
    Checkout { dir: String, branch: String },
    Skip { dir: String, reason: String },
}

impl Display for Action {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Action::Record(meta) => write!(f, "++ {}", meta),
            Action::Forget(meta) => write!(f, "-- {}", meta),
            Action::Clone { url, dir } => write!(
                f,
                "$ {} {} {} {}",
                "git".green(),
                "clone".blue(),
                STYLE.remote_fetch.apply(url),
                STYLE.path.apply(dir)
            ),
            Action::Checkout { dir, branch } => write!(
                f,
                "$ {} {} {} {} {}",
                "git".green(),
                "-C".yellow(),
                STYLE.path.apply(dir),
                "checkout".blue(),
                STYLE.branch.apply(branch)
            ),
            Action::Skip { dir, reason } => {
                write!(f, "{} {}: {}", "~~".yellow(), STYLE.path.apply(dir), reason)
            }
        }
    }
}

/// Refuses a clone that would pass through a symlink, which can lead out of the workspace, or end
/// up in the git directory of another repository, where it could install hooks.
fn check_target(base: &Path, dir: &str) -> Result<(), String> {
    let mut path = base.to_path_buf();
    for part in Path::new(dir) {
        path.push(part);
        if path.is_symlink() {
            return Err(format!("{} is a symbolic link", path.display()));
        }
        if is_git_dir(&path) {
            return Err(format!("{} is a git directory", path.display()));
        }
    }
    Ok(())
}

/// Whether `run_git` would refuse the action, for a dry run to tell.
pub fn check(action: &Action, base: &Path) -> Result<(), String> {
    match action {
        Action::Clone { dir, .. } => check_target(base, dir),
        _ => Ok(()),
    }
}

/// Runs a git-backed action inside `base`, capturing its output. Other actions are no-ops.
pub fn run_git(action: &Action, base: &Path) -> Result<(), String> {
    check(action, base)?;
    let output = match action {
        Action::Clone { url, dir } => command("git", ["clone", "--", url, dir], base).output(),
        Action::Checkout { dir, branch } => {
            command("git", ["-C", dir, "checkout", branch], base).output()
        }
        _ => return Ok(()),
    }
    .map_err(|e| e.to_string())?;

    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}
