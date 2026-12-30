//! Options of `gitter meta` that do not fit together, where clap cannot check it.

use crate::cli::command_line::args::{MetaAddArgs, MetaLabelArgs, RepoArgs};
use crate::contract::Stop;
use crate::style::tip;

pub fn check_add(args: &MetaAddArgs) -> Result<(), Stop> {
    if !args.reads_list() {
        return Ok(());
    }
    if args.name.is_some() {
        let tip = tip("write a path after each address");
        return Err(Stop::refused(format!("--name is for one repository{tip}")));
    }
    if args.clone {
        let tip = tip("run `gitter meta sync` afterwards");
        return Err(Stop::refused(format!("--clone is for one repository{tip}")));
    }
    Ok(())
}

pub fn check_label(repo: &RepoArgs, args: &MetaLabelArgs) -> Result<(), Stop> {
    match (args.repos.is_empty(), &repo.filter) {
        (true, None) => {
            let tip = tip("name them, or select them with --filter");
            Err(Stop::refused(format!("no repositories given{tip}")))
        }
        (false, Some(_)) => Err(Stop::refused("give either repositories or --filter, not both")),
        _ => Ok(()),
    }
}
