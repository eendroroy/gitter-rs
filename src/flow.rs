//! The way of a command through the program, from the arguments to the outcome.

use crate::cli::command_line::{GitterCommand, receive};
use crate::cli::commands::{bash, completion, exec, git, help, list, man, meta, run as saved};
use crate::cli::commands::{script, tidy};
use crate::contract::{Checked, Outcome, Stop};
use crate::validate::validate;
use std::ffi::OsString;

/// Exits by itself only if clap or the configuration files refuse the arguments.
pub async fn run(args: impl IntoIterator<Item = OsString>) -> Result<Outcome, Stop> {
    let Checked {
        command,
        search,
        view,
        how,
        escaped,
    } = validate(receive(args))?;
    let (view, how) = (&view, &how);
    match &command {
        GitterCommand::List(args) => list(search, view, args).await,
        GitterCommand::Git(args) => git(search, view, how, args).await,
        GitterCommand::Exec(args) => exec(search, view, how, args, escaped).await,
        GitterCommand::Bash(args) => bash(search, view, how, args).await,
        GitterCommand::Script(args) => script(search, view, how, args).await,
        GitterCommand::Meta(args) => meta(search, view, args).await,
        GitterCommand::Tidy(args) => tidy(search, view, args).await,
        GitterCommand::Run(args) => saved(args, how.dry_run),
        GitterCommand::Man(args) => man(&search.directory, view, args),
        GitterCommand::Completion(args) => {
            completion(args);
            Ok(Outcome::Good)
        }
        GitterCommand::Help(args) => {
            help(args);
            Ok(Outcome::Good)
        }
    }
}
