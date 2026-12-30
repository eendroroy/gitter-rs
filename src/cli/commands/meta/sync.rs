use super::clone::{Smaller, clone};
use super::{load, matching, no_rows, wrong_remote};
use crate::STYLE;
use crate::cli::command_line::{MetaSyncArgs, RepoArgs};
use crate::cli::print::{Columns, Mark, Report};
use crate::contract::{Outcome, Selection, Stop};
use crate::crash::or_crashed;
use crate::meta::{Metadata, same_url};
use crate::repository::helper::get_remote;
use crate::repository::open::open_if_there;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

pub async fn sync(
    repo: &RepoArgs,
    selection: &Selection,
    file: &Path,
    args: &MetaSyncArgs,
) -> Result<Outcome, Stop> {
    let recorded = load(file)?.repos;
    let mut repos = matching(repo, selection, &recorded)?;
    let (checkout, dry_run) = (!args.no_checkout, args.dry_run);
    let smaller = Smaller {
        blobs: args.filter_blobs,
        depth: args.depth,
    };
    let marks = [Mark::WrongRemote];
    let mut report = Report::new(repo, Columns::of(repo, &repos), &marks, dry_run);

    // Rows appear as clones finish. A dry run has nothing to wait for, so it keeps them in order.
    let jobs = if dry_run { 1 } else { args.jobs.unwrap_or(4).into() };
    let semaphore = Arc::new(Semaphore::new(jobs));

    // One level of directories at a time. A repository inside another one must wait for it: only
    // then can the check for symlinks before the clone see those that the outer one contains.
    let depth = |meta: &Metadata| meta.path.split('/').count();
    repos.sort_by_key(depth);
    for level in repos.chunk_by(|a, b| depth(a) == depth(b)) {
        let mut tasks = JoinSet::new();
        for meta in level.iter().cloned() {
            let base = repo.directory.clone();
            let semaphore = semaphore.clone();
            tasks.spawn(async move {
                let _permit =
                    semaphore.acquire_owned().await.expect("nothing closes the semaphore");
                tokio::task::spawn_blocking(move || {
                    let sync = || Ok(sync_one(&meta, &base, smaller, checkout, dry_run));
                    let (mark, note) = or_crashed(sync).unwrap_or_else(|e| (Mark::Failed, e));
                    (meta, mark, note)
                })
                .await
                .expect("a crash of `sync_one` is already an error")
            });
        }

        while let Some(result) = tasks.join_next().await {
            let (meta, mark, note) = result.expect("nothing in the task panics or cancels it");
            report.repo(mark, &meta, &note);
        }
    }

    report.summary(&no_rows(recorded.len()));
    Ok(Outcome::of(report.has_problems()))
}

fn sync_one(
    meta: &Metadata,
    base: &Path,
    smaller: Smaller,
    checkout: bool,
    dry_run: bool,
) -> (Mark, String) {
    let dir = base.join(&meta.path);
    match open_if_there(&dir) {
        Ok(Some(repository)) => {
            let (_, remote, _) = get_remote(&repository);
            return if same_url(&remote, &meta.url) {
                (Mark::Ok, "already cloned".to_string())
            } else {
                (Mark::WrongRemote, wrong_remote(&remote, &meta.url))
            };
        }
        Ok(None) => {}
        Err(reason) => return (Mark::Failed, reason),
    }
    if dir.exists() && dir.read_dir().is_ok_and(|mut d| d.next().is_some()) {
        let reason = "directory is not empty and not a git repository";
        return (Mark::Failed, reason.to_string());
    }
    match clone(meta, base, smaller.or_recorded(meta), checkout, dry_run) {
        Ok(()) => (Mark::Clone, STYLE.remote_fetch.apply(&meta.shown_url())),
        Err(e) => (Mark::Failed, e),
    }
}
