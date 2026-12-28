use super::{fail, load_or_fail, write_or_fail};
use crate::STYLE;
use crate::cli::gitter::{MetaRemoveArgs, RepoArgs};
use crate::cli::processor::report::{Columns, Mark, Report};
use crate::meta::{Metadata, normalize_path};
use crate::style::tip;
use std::path::Path;

pub fn remove(repo: &RepoArgs, file: &Path, args: &MetaRemoveArgs) {
    let mut data = load_or_fail(file);

    let doomed = find_recorded(&data.repos, &args.repos);
    let removed: Vec<_> = doomed.iter().rev().map(|&i| data.repos.remove(i)).collect();
    if !args.dry_run {
        write_or_fail(file, &data);
    }

    let mut report = Report::new(repo, Columns::of(repo, &removed), &[Mark::Remove], args.dry_run);
    for meta in removed.iter().rev() {
        report.repo(Mark::Remove, meta, &STYLE.remote_fetch.apply(&meta.url));
    }
    report.summary("");
}

/// The positions of the repositories that `targets` name by their path or name, in order; exits
/// with a message if one is not clear.
pub fn find_recorded(repos: &[Metadata], targets: &[String]) -> Vec<usize> {
    let mut found = Vec::new();
    for target in targets {
        let wanted = normalize_path(target);
        let mut matches: Vec<usize> =
            (0..repos.len()).filter(|&i| repos[i].path == wanted).collect();
        if matches.is_empty() {
            matches = (0..repos.len()).filter(|&i| repos[i].name() == wanted).collect();
        }
        match matches.as_slice() {
            [] => fail(format!("{target} is not in the metafile")),
            [i] => found.push(*i),
            _ => fail(format!("{target} is ambiguous{}", tip("use the full path"))),
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}
