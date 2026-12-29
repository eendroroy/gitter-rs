use super::{find_recorded, load_or_fail, write_or_fail};
use crate::STYLE;
use crate::cli::gitter::{MetaRemoveArgs, RepoArgs};
use crate::cli::processor::report::{Columns, Mark, Report};
use std::path::Path;

pub fn remove(repo: &RepoArgs, file: &Path, args: &MetaRemoveArgs) {
    let mut data = load_or_fail(file);

    let doomed = find_recorded(repo, &data.repos, &args.repos);
    let removed: Vec<_> = doomed.iter().rev().map(|&i| data.repos.remove(i)).collect();
    if !args.dry_run {
        write_or_fail(file, &data);
    }

    let mut report = Report::new(repo, Columns::of(repo, &removed), &[Mark::Remove], args.dry_run);
    for meta in removed.iter().rev() {
        report.repo(Mark::Remove, meta, &STYLE.remote_fetch.apply(&meta.shown_url()));
    }
    report.summary("");
}
