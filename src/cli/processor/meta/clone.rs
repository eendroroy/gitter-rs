use crate::cli::processor::helper::command;
use crate::directory::find_repo_dirs::is_git_dir;
use crate::meta::Metadata;
use std::path::Path;

/// Refuses a clone that would pass through a symlink, which can lead out of the workspace, or end
/// up in the git directory of another repository, where it could install hooks.
pub fn check_target(meta: &Metadata, base: &Path) -> Result<(), String> {
    let mut path = base.to_path_buf();
    for part in Path::new(&meta.path) {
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

/// Clones the repository into `base` and checks out its recorded branch, if any and wanted.
/// A dry run only tells whether the target would be refused.
pub fn clone(meta: &Metadata, base: &Path, checkout: bool, dry_run: bool) -> Result<(), String> {
    check_target(meta, base).map_err(|e| format!("clone failed: {e}"))?;
    if dry_run {
        return Ok(());
    }
    git(&["clone", "-q", "--", &meta.url, &meta.path], base)
        .map_err(|e| format!("clone failed: {e}"))?;
    match &meta.branch {
        Some(branch) if checkout => git(&["-C", &meta.path, "checkout", "-q", branch], base)
            .map_err(|e| format!("cloned, but checkout failed: {e}")),
        _ => Ok(()),
    }
}

/// Runs git with its output captured, and returns its standard error if it fails.
fn git(args: &[&str], base: &Path) -> Result<(), String> {
    let output = command("git", args, base).output().map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}
