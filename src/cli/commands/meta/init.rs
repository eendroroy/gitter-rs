use super::write;
use crate::cli::command_line::MetaInitArgs;
use crate::cli::print::{Columns, Mark, Report};
use crate::contract::{Outcome, Stop, View};
use crate::meta::MetaFile;
use crate::style::tip;
use std::path::Path;

pub fn init(view: &View, file: &Path, args: &MetaInitArgs) -> Result<Outcome, Stop> {
    let exists = file.exists();
    if exists && !args.force {
        let tip = tip("overwrite it with --force");
        return Err(Stop::failed(format!("{} already exists{tip}", file.display())));
    }
    if !args.dry_run {
        write(file, &MetaFile::default())?;
    }

    let mark = if exists { Mark::Replace } else { Mark::Create };
    let mut report = Report::new(view, Columns::default(), &[mark], args.dry_run);
    report.row(mark, &file.display().to_string());
    if args.dry_run {
        report.summary("");
    }
    Ok(Outcome::Good)
}
