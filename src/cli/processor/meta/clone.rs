use crate::cli::processor::helper::command;
use crate::directory::find_repo_dirs::is_git_dir;
use crate::meta::{CloneKind, Metadata};
use crate::stop::start;
use crate::style::{reason, show_controls};
use std::path::Path;
use std::process::Stdio;

/// What a clone leaves out: nothing by default.
#[derive(Debug, Default, Clone, Copy)]
pub struct Smaller {
    /// The contents of old files.
    pub blobs: bool,
    /// All but the last commits of each branch.
    pub depth: Option<u32>,
}

impl Smaller {
    /// These options, or without any what the metafile says about the repository.
    pub fn or_recorded(self, meta: &Metadata) -> Self {
        match meta.clone_kind {
            Some(CloneKind::Blobless) if !self.is_any() => Smaller { blobs: true, depth: None },
            Some(CloneKind::Shallow) if !self.is_any() => Smaller { blobs: false, depth: Some(1) },
            _ => self,
        }
    }

    fn is_any(self) -> bool {
        self.blobs || self.depth.is_some()
    }

    fn git_options(self) -> Vec<String> {
        let mut options = Vec::new();
        if self.blobs {
            options.push("--filter=blob:none".to_string());
        }
        if let Some(depth) = self.depth {
            // By itself, `--depth` leaves out all branches but one, also for later fetches.
            options.extend([format!("--depth={depth}"), "--no-single-branch".to_string()]);
        }
        options
    }
}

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
pub fn clone(
    meta: &Metadata,
    base: &Path,
    smaller: Smaller,
    checkout: bool,
    dry_run: bool,
) -> Result<(), String> {
    check_target(meta, base).map_err(|e| format!("clone failed: {e}"))?;
    if dry_run {
        return Ok(());
    }
    let options = smaller.git_options();
    let mut args = vec!["clone", "-q"];
    args.extend(options.iter().map(String::as_str));
    args.extend(["--", &meta.url, &meta.path]);
    git(&args, base).map_err(|e| format!("clone failed: {e}"))?;
    match &meta.branch {
        Some(branch) if checkout => git(&["-C", &meta.path, "checkout", "-q", branch], base)
            .map_err(|e| format!("cloned, but checkout failed: {e}")),
        _ => Ok(()),
    }
}

/// Runs git with its output captured, and returns its standard error if it fails.
fn git(args: &[&str], base: &Path) -> Result<(), String> {
    let mut command = command("git", args, base);
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let output = start(&mut command, false)
        .and_then(|(child, _running)| child.wait_with_output())
        .map_err(|e| format!("cannot run git: {}", reason(&e)))?;
    if output.status.success() {
        Ok(())
    } else {
        // It can have text from the server.
        Err(show_controls(String::from_utf8_lossy(&output.stderr).trim()))
    }
}
