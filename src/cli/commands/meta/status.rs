use super::{load, matching, no_rows, wrong_remote};
use crate::address::without_password;
use crate::cli::command_line::{MetaStatusArgs, RepoArgs};
use crate::cli::find::{Fetch, directory, find_repos_with, warn_undecided};
use crate::cli::print::{Columns, Mark, Report};
use crate::contract::{Outcome, Selection, Stop};
use crate::crash::or_crashed;
use crate::meta::{Metadata, same_url};
use crate::println;
use crate::repository::helper::{get_branch_name, get_dirty, get_remote};
use crate::repository::needed::Needed;
use crate::repository::open::open_if_there;
use crate::repository::properties::{Properties, shown_path};
use crate::style::one_line;
use crate::workspace::repositories::{Repositories, Unreadable};
use git2::Repository;
use serde_json::json;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub async fn status(
    repo: &RepoArgs,
    selection: &Selection,
    file: &Path,
    args: &MetaStatusArgs,
) -> Result<Outcome, Stop> {
    let recorded = load(file)?.repos;
    let base = directory(repo)?;
    // As in `find_repos_with`: the filter chooses where to fetch, unless fetching can change it.
    let filter_first = selection.filter.as_ref().is_none_or(|filter| filter.before_fetch());
    let chosen = if filter_first {
        Some(matching(repo, selection, &recorded)?)
    } else {
        None
    };
    let to_fetch = chosen.as_ref().unwrap_or(&recorded);
    let fetch = Fetch {
        args: args.fetch,
        quiet: args.json,
        more: to_fetch.iter().map(|meta| base.join(&meta.path)).collect(),
    };
    let found = find_repos_with(repo, selection, file, fetch, false, Needed::NONE).await?;
    let repos = match chosen {
        Some(chosen) => chosen,
        None => matching(repo, selection, &recorded)?,
    };
    let untracked = untracked(&found, &recorded, &base);

    if args.json {
        return Ok(print_json(&repos, &untracked, &base));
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
    Ok(Outcome::of(report.has_problems()))
}

fn print_json(repos: &[Metadata], untracked: &[String], base: &Path) -> Outcome {
    let mut problems = false;
    let mut all = Vec::new();
    for meta in repos {
        let state = inspect(meta, base);
        problems |= state.mark.is_problem();
        all.push(json!({
            "path": meta.path,
            "url": meta.shown_url(),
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
    Outcome::of(problems)
}

/// Paths of the repositories that were `found` in the workspace, but are not recorded.
fn untracked(found: &Repositories, recorded: &[Metadata], base: &Path) -> Vec<String> {
    // Not as text, as Windows has other separators than the metafile.
    let known: HashSet<PathBuf> = recorded.iter().map(|m| base.join(&m.path)).collect();
    let untracked = |props: &Properties| {
        let path = props.repo_path.strip_prefix(base).ok()?.to_string_lossy().into_owned();
        (!path.is_empty() && !known.contains(&props.repo_path)).then_some(path)
    };
    // `matching` tells about the recorded ones.
    for Unreadable { props, reason } in &found.undecided {
        if let Some(path) = untracked(props) {
            warn_undecided(&shown_path(&path), reason);
        }
    }
    let unreadable = found.unreadable.iter().map(|failure| &failure.props);
    found.props.iter().chain(unreadable).filter_map(untracked).collect()
}

const NO_REMOTE: &str = "no-remote";
const DETACHED: &str = "detached";
const NO_COMMITS: &str = "no-commits";

/// The state of a recorded repository.
struct State {
    mark: Mark,
    /// The remote or the branch that was found, if it is a wrong one.
    actual: Option<String>,
    /// Why there is no `actual` one, as a word for programs, or why the repository `Failed`.
    reason: Option<String>,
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
        match (self.mark, self.reason.as_deref()) {
            (Mark::WrongRemote, _) => wrong_remote(actual, &meta.url),
            (Mark::WrongBranch, Some(DETACHED)) => "HEAD is detached".to_string(),
            (Mark::WrongBranch, Some(_)) => "no commits yet".to_string(),
            (Mark::WrongBranch, None) => format!("on {}", one_line(actual)),
            (Mark::Failed, reason) => reason.unwrap_or_default().to_string(),
            _ => String::new(),
        }
    }
}

fn inspect(meta: &Metadata, base: &Path) -> State {
    let state = or_crashed(|| {
        let repository = open_if_there(&base.join(&meta.path))?;
        Ok(repository.map_or(State::new(Mark::Missing), |found| compare(meta, &found)))
    });
    state.unwrap_or_else(|reason| State {
        reason: Some(reason),
        ..State::new(Mark::Failed)
    })
}

fn compare(meta: &Metadata, repository: &Repository) -> State {
    let (_, remote, _) = get_remote(repository);
    if !same_url(&remote, &meta.url) {
        let actual = (!remote.is_empty()).then(|| without_password(&remote));
        let reason = actual.is_none().then(|| NO_REMOTE.to_string());
        return State {
            mark: Mark::WrongRemote,
            actual,
            reason,
        };
    }
    let actual = get_branch_name(repository);
    if meta.branch.is_some() && actual != meta.branch {
        let reason = match actual {
            Some(_) => None,
            None if repository.head_detached().unwrap_or(false) => Some(DETACHED.to_string()),
            None => Some(NO_COMMITS.to_string()),
        };
        return State {
            mark: Mark::WrongBranch,
            actual,
            reason,
        };
    }
    State::new(if get_dirty(repository) { Mark::Dirty } else { Mark::Ok })
}
