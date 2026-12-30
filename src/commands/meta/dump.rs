use super::write;
use crate::STYLE;
use crate::cli::args::MetaDumpArgs;
use crate::contract::{Found, Outcome, Plan, Search, Stop, View};
use crate::meta::{MetaFile, Metadata, store};
use crate::print::{Columns, Mark, Report};
use crate::repository::needed::Needed;
use crate::repository::properties::shown_path;
use crate::workspace::find_repo_dirs::open_directory;
use crate::workspace::repositories::Unreadable;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub fn dump<'a>(
    search: Search,
    view: &'a View,
    file: PathBuf,
    args: &'a MetaDumpArgs,
) -> Result<Plan<'a>, Stop> {
    let base = open_directory(&search.directory).map_err(Stop::failed)?;

    let (old, mut data) = if args.replace {
        // About to be replaced, so an unreadable file only means that there is nothing to compare.
        let old = store::load(&file).map(|data| data.repos).unwrap_or_default();
        (old, MetaFile::default())
    } else {
        let data = store::load_or_default(&file).map_err(Stop::failed)?;
        (data.repos.clone(), data)
    };
    if args.prune {
        data.repos.retain(|meta| !is_gone(&base.join(&meta.path)));
    }

    let search = Search {
        metafile: Some(file.clone()),
        needed: Needed::REMOTE | Needed::BRANCH,
        ..search
    };
    Ok(Plan::search(search, move |found| record(&found, view, &file, args, &old, data)))
}

/// Adds what was `found` to `data`, and writes it. `old` is what the metafile had before.
fn record(
    Found { base, repos: found, .. }: &Found,
    view: &View,
    file: &Path,
    args: &MetaDumpArgs,
    old: &[Metadata],
    mut data: MetaFile,
) -> Result<Outcome, Stop> {
    let mut skipped = Vec::new();
    for status in found.props.iter() {
        let Ok(relative) = status.repo_path.strip_prefix(base) else {
            continue;
        };
        let path = relative.to_string_lossy().to_string();
        if path.is_empty() {
            continue;
        }
        if status.remote_fetch.is_empty() {
            skipped.push((path, "no remote".to_string()));
            continue;
        }

        let branch = status.on_branch.then(|| status.branch.clone());
        let mut meta = Metadata::new(&path, &status.remote_fetch, branch);
        // Only the metafile knows them.
        if let Some(was) = old.iter().find(|was| was.path == meta.path) {
            meta.labels = was.labels.clone();
            meta.clone_kind = was.clone_kind;
        }
        // A metafile with such an entry could not be read any more.
        if let Err(problem) = meta.validate() {
            skipped.push((path, problem));
            continue;
        }
        // Such as a backslash, which separates directories in a metafile. It would be another path.
        if base.join(&meta.path) != status.repo_path {
            let problem = format!("path {path:?} has a character that the metafile cannot have");
            skipped.push((path, problem));
            continue;
        }
        match data.repos.iter_mut().find(|m| m.path == meta.path) {
            Some(existing) => *existing = meta,
            None => data.repos.push(meta),
        }
    }
    for Unreadable { props, reason } in found.unreadable.iter().chain(&found.undecided) {
        let Ok(relative) = props.repo_path.strip_prefix(base) else {
            continue;
        };
        let path = relative.to_string_lossy().to_string();
        if path.is_empty() {
            continue;
        }
        // It is there, so `--replace` must not remove what is known about it. Not compared as text, as
        // Windows has other separators than the metafile.
        let was = old.iter().find(|was| base.join(&was.path) == props.repo_path);
        if let Some(was) = was.filter(|_| args.replace) {
            data.repos.push(was.clone());
        }
        skipped.push((path, reason.clone()));
    }
    if args.replace {
        // They may be there, as these directories were not searched.
        let kept = old.iter().filter(|was| {
            let path = base.join(&was.path);
            found.unopened.iter().any(|dir| path.starts_with(dir))
                && !data.repos.iter().any(|meta| meta.path == was.path)
        });
        let kept: Vec<_> = kept.cloned().collect();
        data.repos.extend(kept);
    }
    // Also of those that were not found, or that the filter leaves out.
    data.repos.iter_mut().for_each(|meta| meta.url = meta.shown_url());
    data.repos.sort_by(|a, b| a.path.cmp(&b.path));

    if !args.dry_run {
        write(file, &data)?;
    }

    let changes = diff(old, &data.repos);
    let rows = changes
        .iter()
        .map(|(_, meta, _)| (shown_path(&meta.path), meta.branch.as_deref().unwrap_or("-")))
        .chain(skipped.iter().map(|(path, _)| (shown_path(path), "")));
    let marks = [Mark::Add, Mark::Update, Mark::Remove, Mark::Skip];
    let mut report = Report::new(view, Columns::new(view, rows), &marks, args.dry_run);
    for (mark, meta, was) in &changes {
        report.repo(
            *mark,
            meta,
            &format!("{}{}", STYLE.remote_fetch.apply(&meta.shown_url()), was),
        );
    }
    skipped
        .iter()
        .for_each(|(path, note)| report.path(Mark::Skip, &shown_path(path), note));
    report.summary("The metafile is up to date.");
    Ok(Outcome::Good)
}

/// Whether it is certain that there is nothing at `path`. It is not if a directory above it cannot
/// be opened.
fn is_gone(path: &Path) -> bool {
    path.metadata()
        .is_err_and(|e| matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory))
}

/// What changed between two lists of repositories, by path. Updates tell the previous values.
fn diff<'a>(old: &'a [Metadata], new: &'a [Metadata]) -> Vec<(Mark, &'a Metadata, String)> {
    let mut changes = Vec::new();
    for meta in new {
        match old.iter().find(|m| m.path == meta.path) {
            None => changes.push((Mark::Add, meta, String::new())),
            Some(was) if was != meta => {
                let mut note = Vec::new();
                if was.branch != meta.branch {
                    note.push(format!("branch was {}", was.branch.as_deref().unwrap_or("not set")));
                }
                if was.shown_url() != meta.url {
                    note.push(format!("url was {}", was.shown_url()));
                } else if was.url != meta.url {
                    note.push("without the name or password".to_string());
                }
                changes.push((Mark::Update, meta, format!("  ({})", note.join(", "))));
            }
            Some(_) => {}
        }
    }
    let gone = old.iter().filter(|m| !new.iter().any(|n| n.path == m.path));
    changes.extend(gone.map(|meta| (Mark::Remove, meta, String::new())));
    changes.sort_by(|a, b| a.1.path.cmp(&b.1.path));
    changes
}
