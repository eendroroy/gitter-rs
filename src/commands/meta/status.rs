use super::{has_address, load, matching, no_rows, wrong_remote};
use crate::address::without_password;
use crate::cli::args::MetaStatusArgs;
use crate::contract::{Fetch, Outcome, Plan, Search, Stop, View};
use crate::crash::or_crashed;
use crate::meta::Metadata;
use crate::print::{Columns, Mark, Report, warn_undecided};
use crate::println;
use crate::repository::helper::{get_branch_name, get_changes, get_remote};
use crate::repository::open::open_if_there;
use crate::repository::properties::Properties;
use crate::repository::shown::shown_path;
use crate::style::one_line;
use crate::workspace::find_repo_dirs::open_directory;
use crate::workspace::repositories::{Repositories, Unreadable};
use git2::Repository;
use serde_json::json;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub fn status<'a>(
    search: Search,
    view: &'a View,
    file: PathBuf,
    args: &MetaStatusArgs,
) -> Result<Plan<'a>, Stop> {
    let recorded = load(&file)?.repos;
    let base = open_directory(&search.directory).map_err(Stop::failed)?;
    // As in `find_repos`: the filter chooses where to fetch, unless fetching can change it.
    let filter_first = search.selection.filter.as_ref().is_none_or(|filter| filter.before_fetch());
    let chosen = if filter_first { Some(matching(&search, &recorded)?) } else { None };
    let to_fetch = chosen.as_ref().unwrap_or(&recorded);
    let fetch = Fetch {
        args: args.fetch,
        quiet: args.json,
        more: to_fetch.iter().map(|meta| base.join(&meta.path)).collect(),
    };
    let search = Search {
        metafile: Some(file),
        fetch,
        ..search
    };
    let json = args.json;
    Ok(Plan::search(search, move |found| {
        let repos = match chosen {
            Some(chosen) => chosen,
            None => matching(&found.search, &recorded)?,
        };
        let untracked = untracked(&found.repos, &recorded, &found.base);
        Ok(if json {
            print_json(&repos, &untracked, &found.base)
        } else {
            print_rows(view, &repos, &untracked, &found.base, recorded.len())
        })
    }))
}

/// `recorded` is how many repositories the metafile has, also those that the filter leaves out.
fn print_rows(
    view: &View,
    repos: &[Metadata],
    untracked: &[String],
    base: &Path,
    recorded: usize,
) -> Outcome {
    let marks = [Mark::WrongBranch];
    let mut report = Report::new(view, Columns::of(view, repos), &marks, false);
    for meta in repos {
        let state = inspect(meta, base);
        report.repo(state.mark, meta, &state.note(meta));
    }
    untracked
        .iter()
        .for_each(|path| report.path(Mark::Untracked, &shown_path(path), ""));

    report.summary(&no_rows(recorded));
    Outcome::of(report.has_problems())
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
    let (name, remote, _) = get_remote(repository);
    if !has_address(repository, &name, &remote, &meta.url) {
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
    let is_dirty = get_changes(repository).is_some_and(|count| count > 0);
    State::new(if is_dirty { Mark::Dirty } else { Mark::Ok })
}
