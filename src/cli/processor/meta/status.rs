use super::{load_or_fail, matching, no_rows, wrong_remote};
use crate::cli::gitter::{MetaStatusArgs, RepoArgs};
use crate::cli::processor::helper::{fetch, find_repos_with};
use crate::cli::processor::report::{Columns, Mark, Report};
use crate::directory::find_repo_dirs::open_directory;
use crate::meta::{Metadata, same_url};
use crate::repository::helper::{get_branch_name, get_dirty, get_remote};
use crate::repository::needed::Needed;
use crate::repository::repositories::shown_path;
use anstream::println;
use serde_json::json;
use std::collections::HashSet;
use std::path::Path;

pub async fn status(repo: &RepoArgs, file: &Path, args: &MetaStatusArgs) {
    let recorded = load_or_fail(file).repos;
    let base = open_directory(&repo.directory);
    let recorded_dirs = recorded.iter().map(|meta| base.join(&meta.path));
    fetch(repo, &args.fetch, recorded_dirs);
    let repos = matching(repo, &recorded);
    let untracked = find_untracked(repo, file, &recorded, &base).await;

    if args.json {
        print_json(&repos, &untracked, &base);
        return;
    }

    let marks = [Mark::WrongBranch];
    let mut report = Report::new(repo, Columns::of(repo, &repos), &marks, false);
    for meta in &repos {
        let state = inspect(meta, &base);
        report.repo(state.mark, meta, &state.note(meta));
    }
    untracked
        .iter()
        .for_each(|path| report.path(Mark::Untracked, &shown_path(path), ""));

    report.summary(&no_rows(recorded.len()));
    if report.has_problems() {
        std::process::exit(1);
    }
}

fn print_json(repos: &[Metadata], untracked: &[String], base: &Path) {
    let mut problems = false;
    let mut all = Vec::new();
    for meta in repos {
        let state = inspect(meta, base);
        problems |= state.mark.is_problem();
        all.push(json!({
            "path": meta.path,
            "url": meta.url,
            "branch": meta.branch,
            "status": state.mark.text(false),
            "actual": state.actual,
            "reason": state.reason,
        }));
    }
    let word = Mark::Untracked.text(false);
    all.extend(untracked.iter().map(|path| {
        json!({
            "path": path,
            "url": null,
            "branch": null,
            "status": word,
            "actual": null,
            "reason": null,
        })
    }));
    println!("{:#}", serde_json::Value::from(all));
    if problems {
        std::process::exit(1);
    }
}

/// Paths of the repositories in the workspace that are not recorded.
async fn find_untracked(
    repo: &RepoArgs,
    file: &Path,
    recorded: &[Metadata],
    base: &Path,
) -> Vec<String> {
    let known: HashSet<&str> = recorded.iter().map(|m| m.path.as_str()).collect();
    let found = find_repos_with(repo, file, false, Needed::NONE).await;
    found
        .props
        .iter()
        .filter_map(|repo| Path::new(&repo.repo_path).strip_prefix(base).ok())
        .map(|path| path.to_string_lossy().into_owned())
        .filter(|path| !path.is_empty() && !known.contains(path.as_str()))
        .collect()
}

const NO_REMOTE: &str = "no-remote";
const DETACHED: &str = "detached";
const NO_COMMITS: &str = "no-commits";

/// The state of a recorded repository.
struct State {
    mark: Mark,
    /// The remote or the branch that was found, if it is a wrong one.
    actual: Option<String>,
    /// Why there is no `actual` one, as a word for programs.
    reason: Option<&'static str>,
}

impl State {
    fn new(mark: Mark) -> Self {
        State {
            mark,
            actual: None,
            reason: None,
        }
    }

    /// Explains the state to people.
    fn note(&self, meta: &Metadata) -> String {
        let actual = self.actual.as_deref().unwrap_or("");
        match (self.mark, self.reason) {
            (Mark::WrongRemote, _) => wrong_remote(actual, &meta.url),
            (Mark::WrongBranch, Some(DETACHED)) => "HEAD is detached".to_string(),
            (Mark::WrongBranch, Some(_)) => "no commits yet".to_string(),
            (Mark::WrongBranch, None) => format!("on {actual}"),
            _ => String::new(),
        }
    }
}

fn inspect(meta: &Metadata, base: &Path) -> State {
    let Ok(repository) = git2::Repository::open(base.join(&meta.path)) else {
        return State::new(Mark::Missing);
    };
    let (_, remote, _) = get_remote(&repository);
    if !same_url(&remote, &meta.url) {
        let actual = (!remote.is_empty()).then_some(remote);
        let reason = actual.is_none().then_some(NO_REMOTE);
        return State {
            mark: Mark::WrongRemote,
            actual,
            reason,
        };
    }
    let actual = get_branch_name(&repository);
    if meta.branch.is_some() && actual != meta.branch {
        let reason = match actual {
            Some(_) => None,
            None if repository.head_detached().unwrap_or(false) => Some(DETACHED),
            None => Some(NO_COMMITS),
        };
        return State {
            mark: Mark::WrongBranch,
            actual,
            reason,
        };
    }
    State::new(if get_dirty(&repository) { Mark::Dirty } else { Mark::Ok })
}
