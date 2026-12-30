//! The way of a command through the program, from the arguments to the outcome.

use crate::cli::command_line::{GitterCommand, receive};
use crate::cli::commands::{bash, completion, exec, git, help, list, man, meta, run as saved};
use crate::cli::commands::{script, tidy};
use crate::contract::{Checked, Outcome, Stop};
use crate::validate::validate;
use std::ffi::OsString;

/// Exits by itself only if clap or the configuration files refuse the arguments.
pub async fn run(args: impl IntoIterator<Item = OsString>) -> Result<Outcome, Stop> {
    let checked = validate(receive(args))?;
    let Checked {
        command,
        repo,
        output,
        selection,
    } = &checked;
    match command {
        GitterCommand::List(args) => list(repo, selection, args).await,
        GitterCommand::Git(args) => git(repo, selection, output, args).await,
        GitterCommand::Exec(args) => exec(repo, selection, output, args).await,
        GitterCommand::Bash(args) => bash(repo, selection, output, args).await,
        GitterCommand::Script(args) => script(repo, selection, output, args).await,
        GitterCommand::Meta(args) => meta(repo, selection, args).await,
        GitterCommand::Tidy(args) => tidy(repo, selection, args).await,
        GitterCommand::Run(args) => saved(args, output.dry_run),
        GitterCommand::Man(args) => man(repo, args),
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
