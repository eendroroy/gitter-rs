use super::report::{Columns, Mark, Report};
use super::{fail, write_or_fail};
use crate::cli::gitter::{MetaInitArgs, RepoArgs};
use crate::meta::MetaFile;
use std::path::Path;

pub fn init(repo: &RepoArgs, file: &Path, args: &MetaInitArgs) {
    let exists = file.exists();
    if exists && !args.force {
        fail(format!("{} already exists (use --force to overwrite)", file.display()));
    }
    if !args.dry_run {
        write_or_fail(file, &MetaFile::default());
    }

    let mark = if exists { Mark::Replace } else { Mark::Create };
    let mut report = Report::new(repo, Columns::default(), &[mark], args.dry_run);
    report.row(mark, &file.display().to_string());
    if args.dry_run {
        report.summary("");
    }
}
