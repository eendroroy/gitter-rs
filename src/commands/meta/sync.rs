use super::clone::{Smaller, clone};
use super::{has_address, load, matching, no_rows, wrong_remote};
use crate::STYLE;
use crate::address::without_password;
use crate::cli::args::MetaSyncArgs;
use crate::contract::{Outcome, Search, Stop, View};
use crate::crash::or_crashed;
use crate::meta::Metadata;
use crate::print::{Columns, Mark, Report};
use crate::repository::helper::{get_remote, get_written_urls};
use crate::repository::open::open_if_there;
use crate::style::{one_line, show_controls};
use git2::Repository;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

pub async fn sync(
    search: &Search,
    view: &View,
    file: &Path,
    args: &MetaSyncArgs,
) -> Result<Outcome, Stop> {
    let recorded = load(file)?.repos;
    let mut repos = matching(search, &recorded)?;
    let (checkout, update, dry_run) = (!args.no_checkout, args.update_urls, args.dry_run);
    let smaller = Smaller {
        blobs: args.filter_blobs,
        depth: args.depth,
    };
    let marks = [Mark::WrongRemote];
    let mut report = Report::new(view, Columns::of(view, &repos), &marks, dry_run);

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
            let base = search.directory.clone();
            let semaphore = semaphore.clone();
            tasks.spawn(async move {
                let _permit =
                    semaphore.acquire_owned().await.expect("nothing closes the semaphore");
                tokio::task::spawn_blocking(move || {
                    let sync = || Ok(sync_one(&meta, &base, smaller, checkout, update, dry_run));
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
    update: bool,
    dry_run: bool,
) -> (Mark, String) {
    let dir = base.join(&meta.path);
    match open_if_there(&dir) {
        Ok(Some(repository)) => {
            let (name, remote, _) = get_remote(&repository);
            return if has_address(&repository, &name, &remote, &meta.url) {
                (Mark::Ok, "already cloned".to_string())
            } else if update && !remote.is_empty() {
                update_url(&repository, &name, &remote, meta, dry_run)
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

/// Gives the remote the recorded address. The row has both, as Git pushes to the new one from now on.
/// What signs in at the old server is not for the new one.
fn update_url(
    repository: &Repository,
    remote: &str,
    actual: &str,
    meta: &Metadata,
    dry_run: bool,
) -> (Mark, String) {
    let (written, push) = get_written_urls(repository, remote);
    let old = written.as_deref().unwrap_or(actual);
    if !dry_run && let Err(e) = repository.remote_set_url(remote, &meta.url) {
        return (Mark::Failed, format!("cannot set the address: {}", show_controls(e.message())));
    }
    let shown = |url: &str| one_line(&without_password(url));
    let mut note = format!("{} -> {}", shown(old), meta.shown_url());
    if without_password(old) != old {
        note += ", without the name or password of the old one";
    }
    if let Some(push) = push {
        note += &format!(", still pushes to {}", shown(&push));
    }
    (Mark::Update, note)
}
