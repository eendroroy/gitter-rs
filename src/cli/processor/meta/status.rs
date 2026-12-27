use super::{NO_REPOS, load_or_fail, wrong_remote};
use crate::cli::gitter::{MetaStatusArgs, RepoArgs};
use crate::cli::processor::helper::find_repos;
use crate::cli::processor::report::{Columns, Mark, Report};
use crate::directory::find_repo_dirs::open_directory;
use crate::meta::{Metadata, same_url};
use crate::repository::helper::{get_branch_name, get_current_branch, get_dirty, get_remote};
use crate::repository::needed::Needed;
use anstream::println;
use serde_json::json;
use std::collections::HashSet;
use std::path::Path;

pub async fn status(repo: &RepoArgs, file: &Path, args: &MetaStatusArgs) {
    let repos = load_or_fail(file).repos;
    let base = open_directory(&repo.directory);
    let untracked = find_untracked(repo, &repos, &base).await;

    if args.json {
        print_json(&repos, &untracked, &base);
        return;
    }

    let marks = [Mark::WrongBranch];
    let mut report = Report::new(repo, Columns::of(repo, &repos), &marks, false);
    for meta in &repos {
        let (mark, _, note) = inspect(meta, &base);
        report.repo(mark, meta, &note);
    }
    untracked.iter().for_each(|path| report.path(Mark::Untracked, path, ""));

    report.summary(NO_REPOS);
    if report.has_problems() {
        std::process::exit(1);
    }
}

fn print_json(repos: &[Metadata], untracked: &[String], base: &Path) {
    let mut problems = false;
    let mut all = Vec::new();
    for meta in repos {
        let (mark, actual, _) = inspect(meta, base);
        problems |= mark.is_problem();
        all.push(json!({
            "path": meta.path,
            "url": meta.url,
            "branch": meta.branch,
            "status": mark.text(false),
            "actual": actual,
        }));
    }
    let word = Mark::Untracked.text(false);
    all.extend(untracked.iter().map(|path| json!({ "path": path, "status": word })));
    println!("{:#}", serde_json::Value::from(all));
    if problems {
        std::process::exit(1);
    }
}

/// Paths of the repositories in the workspace that are not recorded.
async fn find_untracked(repo: &RepoArgs, repos: &[Metadata], base: &Path) -> Vec<String> {
    let known: HashSet<&str> = repos.iter().map(|m| m.path.as_str()).collect();
    let found = find_repos(repo, Needed::NONE).await;
    found
        .props
        .iter()
        .filter_map(|repo| Path::new(&repo.repo_path).strip_prefix(base).ok())
        .map(|path| path.to_string_lossy().into_owned())
        .filter(|path| !path.is_empty() && !known.contains(path.as_str()))
        .collect()
}

/// The state of a recorded repository, with the actual remote or branch if it is a wrong one, and
/// a note that explains it.
fn inspect(meta: &Metadata, base: &Path) -> (Mark, Option<String>, String) {
    let Ok(repository) = git2::Repository::open(base.join(&meta.path)) else {
        return (Mark::Missing, None, String::new());
    };
    let (_, remote, _) = get_remote(&repository);
    if !same_url(&remote, &meta.url) {
        let note = wrong_remote(&remote, &meta.url);
        return (Mark::WrongRemote, Some(remote), note);
    }
    let current = get_branch_name(&repository);
    if meta.branch.is_some() && current != meta.branch {
        // The display text cannot tell these apart: a real branch may be named "detached".
        let note = match current {
            Some(branch) => format!("on {branch}"),
            None if repository.head_detached().unwrap_or(false) => "HEAD is detached".to_string(),
            None => "no commits yet".to_string(),
        };
        return (Mark::WrongBranch, Some(get_current_branch(&repository)), note);
    }
    let mark = if get_dirty(&repository) { Mark::Dirty } else { Mark::Ok };
    (mark, None, String::new())
}
