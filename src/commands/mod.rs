//! What each command means: `plan` chooses the command, which says what it needs, and does its own
//! work.

mod bash;
mod completion;
mod exec;
mod git;
mod help;
mod list;
mod man;
mod meta;
mod run;
mod script;
mod tidy;

use crate::cli::args::GitterCommand;
use crate::contract::{Outcome, Plan, Search, Stop, View};
use bash::bash;
use completion::completion;
use exec::exec;
use git::git;
use help::help;
use list::list;
use man::man;
use meta::meta;
use run::run;
use script::script;
use tidy::tidy;

/// What `command` needs. Nothing is done yet, but the files that decide what to search for are read,
/// so that a missing script or a broken metafile stops it before the search.
pub fn plan<'a>(
    command: &'a GitterCommand,
    search: Search,
    view: &'a View,
    dry_run: bool,
    escaped: bool,
) -> Result<Plan<'a>, Stop> {
    Ok(match command {
        GitterCommand::List(args) => list(search, view, args),
        GitterCommand::Git(args) => git(search, view, args),
        GitterCommand::Exec(args) => exec(search, view, args, escaped),
        GitterCommand::Bash(args) => bash(search, view, args),
        GitterCommand::Script(args) => script(search, view, args)?,
        GitterCommand::Meta(args) => meta(search, view, args)?,
        GitterCommand::Tidy(args) => tidy(search, view, args),
        GitterCommand::Run(args) => Plan::direct(async move { run(args, dry_run) }),
        GitterCommand::Man(args) => Plan::direct(async move { man(&search.directory, view, args) }),
        GitterCommand::Completion(args) => Plan::direct(async {
            completion(args);
            Ok(Outcome::Good)
        }),
        GitterCommand::Help(args) => Plan::direct(async {
            help(args);
            Ok(Outcome::Good)
        }),
    })
}
