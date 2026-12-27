use super::{fail, load_or_fail, write_or_fail};
use crate::STYLE;
use crate::cli::gitter::{MetaRemoveArgs, RepoArgs};
use crate::cli::processor::report::{Columns, Mark, Report};
use crate::meta::normalize_path;
use crate::style::tip;
use std::path::Path;

pub fn remove(repo: &RepoArgs, file: &Path, args: &MetaRemoveArgs) {
    let mut data = load_or_fail(file);

    let mut doomed = Vec::new();
    for target in &args.repos {
        let wanted = normalize_path(target);
        let mut matches: Vec<usize> =
            (0..data.repos.len()).filter(|&i| data.repos[i].path == wanted).collect();
        if matches.is_empty() {
            matches = (0..data.repos.len()).filter(|&i| data.repos[i].name() == wanted).collect();
        }
        match matches.as_slice() {
            [] => fail(format!("{} is not in the metafile", target)),
            [i] => doomed.push(*i),
            _ => fail(format!("{} is ambiguous{}", target, tip("use the full path"))),
        }
    }
    doomed.sort_unstable();
    doomed.dedup();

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
