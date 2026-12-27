use super::{fail, write_or_fail};
use crate::cli::gitter::{MetaInitArgs, RepoArgs};
use crate::cli::processor::report::{Columns, Mark, Report};
use crate::meta::MetaFile;
use crate::style::tip;
use std::path::Path;

pub fn init(repo: &RepoArgs, file: &Path, args: &MetaInitArgs) {
    let exists = file.exists();
    if exists && !args.force {
        fail(format!("{} already exists{}", file.display(), tip("overwrite it with --force")));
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
