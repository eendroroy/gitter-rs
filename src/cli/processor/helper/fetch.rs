use super::command;
use super::run_parallel::run_parallel;
use super::run_per_repo::problem;
use crate::cli::gitter::FetchArgs;
use crate::eprintln;
use crate::print_warn;
use crate::repository::properties::shown_path;
use crate::style::show_controls;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Stdio;

const JOBS: usize = 8;

/// What to fetch before anything is read. By default, nothing.
#[derive(Default)]
pub struct Fetch {
    pub args: FetchArgs,
    /// Without the note that it fetches, for `--json`.
    pub quiet: bool,
    /// Repositories that the search may not find. Those that do not exist are left out.
    pub more: Vec<PathBuf>,
}

/// With `--fetch`, runs `git fetch` in the repositories that were `found` below `base`, and in
/// `more`. One that fails is only a warning, as its details can still be shown.
pub fn fetch(Fetch { args, quiet, more }: &Fetch, found: &[PathBuf], base: &Path) {
    if !args.fetch {
        return;
    }
    let mut dirs = [found, more].concat();
    dirs.sort();
    dirs.dedup();
    // Linked worktrees share what is fetched, so once is enough, and more would wait for a lock.
    let mut seen = HashSet::new();
    dirs.retain(|dir| common_with_remote(dir).is_some_and(|common| seen.insert(common)));

    if !dirs.is_empty() && !quiet {
        let count = dirs.len();
        let word = if count == 1 { "repository" } else { "repositories" };
        eprintln!("Fetching in {count} {word} ...");
    }
    let commands: Vec<_> = dirs
        .iter()
        .map(|dir| {
            let mut command = command("git", ["fetch", "--quiet"], dir);
            // Several at once cannot ask for a password.
            command.env("GIT_TERMINAL_PROMPT", "0").stdout(Stdio::null());
            command
        })
        .collect();
    let jobs = args.jobs.map_or(JOBS, usize::from).min(commands.len());
    run_parallel(commands, jobs, false, args.timeout, |index, finished| {
        if let Some(problem) = problem(&finished.status) {
            let (_, errors) = finished.texts();
            // The last thing git says is often only general advice. A limit says enough by itself.
            let reason = errors
                .lines()
                .find_map(|line| line.strip_prefix("fatal: ").or(line.strip_prefix("error: ")))
                .filter(|_| finished.status.is_ok())
                .unwrap_or(&problem);
            print_warn!("{} not fetched: {}", shown(&dirs[index], base), show_controls(reason));
        }
    });
}

/// Where the repository keeps its remote-tracking branches, or `None` if it has no remote.
fn common_with_remote(dir: &Path) -> Option<PathBuf> {
    let repository = git2::Repository::open(dir).ok()?;
    let common = repository.commondir();
    let has_remote = !repository.remotes().ok()?.is_empty();
    has_remote.then(|| common.canonicalize().unwrap_or_else(|_| common.to_path_buf()))
}

fn shown(dir: &Path, base: &Path) -> String {
    match dir.strip_prefix(base) {
        Ok(path) if path.as_os_str().is_empty() => ".".to_string(),
        Ok(path) => shown_path(&path.to_string_lossy()),
        Err(_) => dir.display().to_string(),
    }
}
