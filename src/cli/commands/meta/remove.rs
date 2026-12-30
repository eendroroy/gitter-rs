use super::{find_recorded, load, write};
use crate::STYLE;
use crate::cli::command_line::{MetaRemoveArgs, RepoArgs};
use crate::cli::print::{Columns, Mark, Report};
use crate::contract::{Outcome, Stop};
use std::path::Path;

pub fn remove(repo: &RepoArgs, file: &Path, args: &MetaRemoveArgs) -> Result<Outcome, Stop> {
    let mut data = load(file)?;

    let doomed = find_recorded(repo, &data.repos, &args.repos)?;
    let removed: Vec<_> = doomed.iter().rev().map(|&i| data.repos.remove(i)).collect();
    if !args.dry_run {
        write(file, &data)?;
    }

    let mut report = Report::new(repo, Columns::of(repo, &removed), &[Mark::Remove], args.dry_run);
    for meta in removed.iter().rev() {
        report.repo(Mark::Remove, meta, &STYLE.remote_fetch.apply(&meta.shown_url()));
    }
    report.summary("");
    Ok(Outcome::Good)
}
