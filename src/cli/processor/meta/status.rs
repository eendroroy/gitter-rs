use super::{fail, load_or_fail, resolve_file};
use crate::cli::gitter::{MetaStatusArgs, RepoArgs};
use crate::cli::processor::helper::find_repos;
use crate::meta::{Metadata, same_url};
use crate::repository::helper::{get_branch_name, get_current_branch, get_dirty, get_remote};
use crate::repository::needed::Needed;
use colored::Colorize;
use serde_json::json;
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

enum State {
    Ok,
    Dirty,
    Missing,
    WrongRemote(String),
    WrongBranch(String),
}

pub async fn status(repo: &RepoArgs, root_file: &Option<PathBuf>, args: &MetaStatusArgs) {
    let directory = &repo.directory;
    let file = resolve_file(repo, root_file, &args.file.file);
    let data = load_or_fail(&file);
    let base = fs::canonicalize(directory).unwrap_or_else(|e| fail(e));

    let mut problems = 0;
    let mut report = Vec::new();
    for meta in &data.repos {
        let state = inspect(meta, &base);
        if !matches!(state, State::Ok | State::Dirty) {
            problems += 1;
        }
        let (word, actual) = match &state {
            State::Ok => ("ok", None),
            State::Dirty => ("dirty", None),
            State::Missing => ("missing", None),
            State::WrongRemote(r) => ("wrong-remote", Some(r)),
            State::WrongBranch(b) => ("wrong-branch", Some(b)),
        };
        if args.json {
            report.push(json!({
                "path": meta.path,
                "url": meta.url,
                "branch": meta.branch,
                "status": word,
                "actual": actual,
            }));
            continue;
        }
        let text = actual.map_or_else(|| word.to_string(), |a| format!("{} ({})", word, a));
        let label = match state {
            State::Ok => text.green(),
            State::Dirty => text.yellow(),
            _ => text.red(),
        };
        println!("{:<10} {}", label.bold(), meta);
    }

    let known: HashSet<&str> = data.repos.iter().map(|m| m.path.as_str()).collect();
    let found = find_repos(repo, Needed::NONE).await;
    for repo in found.props.iter() {
        let Ok(relative) = Path::new(&repo.repo_path).strip_prefix(&base) else {
            continue;
        };
        let path = relative.to_string_lossy();
        if !path.is_empty() && !known.contains(path.as_ref()) {
            if args.json {
                report.push(json!({ "path": path, "status": "untracked" }));
            } else {
                println!("{:<10} {}", "untracked".cyan().bold(), path);
            }
        }
    }

    if args.json {
        println!("{:#}", serde_json::Value::from(report));
    }

    if problems > 0 {
        std::process::exit(1);
    }
}

fn inspect(meta: &Metadata, base: &Path) -> State {
    let Ok(repository) = git2::Repository::open(base.join(&meta.path)) else {
        return State::Missing;
    };
    let (_, remote, _) = get_remote(&repository);
    if !same_url(&remote, &meta.url) {
        return State::WrongRemote(remote);
    }
    if let Some(branch) = &meta.branch
        && get_branch_name(&repository).as_ref() != Some(branch)
    {
        return State::WrongBranch(get_current_branch(&repository));
    }
    if get_dirty(&repository) { State::Dirty } else { State::Ok }
}
