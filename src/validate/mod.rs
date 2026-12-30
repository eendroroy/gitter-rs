//! Refuses what the request alone shows to be wrong, before anything is read or done.

mod meta;
mod selection;

use crate::cli::command_line::args::{GitterCommand, MetaCommand, RepoArgs};
use crate::contract::{Checked, Request, Selection, Stop};
use meta::{check_add, check_label};
use selection::{filter, sort_order};

pub fn validate(request: Request) -> Result<Checked, Stop> {
    let Request { command, repo, output } = request;
    let selection = check(&command, &repo)?;
    Ok(Checked {
        command,
        repo,
        output,
        selection,
    })
}

/// Checks only what the command uses. A default from a configuration file must not stop one that has
/// no use for it.
fn check(command: &GitterCommand, repo: &RepoArgs) -> Result<Selection, Stop> {
    match command {
        GitterCommand::List(_)
        | GitterCommand::Git(_)
        | GitterCommand::Exec(_)
        | GitterCommand::Bash(_)
        | GitterCommand::Script(_)
        | GitterCommand::Tidy(_) => searched(repo),
        GitterCommand::Meta(args) => match &args.command {
            None | Some(MetaCommand::Status(_) | MetaCommand::Dump(_)) => searched(repo),
            Some(MetaCommand::List(_) | MetaCommand::Sync(_)) => recorded(repo),
            Some(MetaCommand::Label(args) | MetaCommand::Unlabel(args)) => {
                check_label(repo, args)?;
                recorded(repo)
            }
            Some(MetaCommand::Add(args)) => {
                check_add(args)?;
                Ok(Selection::default())
            }
            Some(MetaCommand::Init(_) | MetaCommand::Remove(_)) => Ok(Selection::default()),
        },
        GitterCommand::Run(_)
        | GitterCommand::Completion(_)
        | GitterCommand::Man(_)
        | GitterCommand::Help(_) => Ok(Selection::default()),
    }
}

/// For a command that looks for repositories.
fn searched(repo: &RepoArgs) -> Result<Selection, Stop> {
    let sort = sort_order(repo)?;
    Ok(Selection { filter: filter(repo)?, sort })
}

/// For a command that takes them from the metafile, in the order that they have there.
fn recorded(repo: &RepoArgs) -> Result<Selection, Stop> {
    Ok(Selection {
        filter: filter(repo)?,
        ..Selection::default()
    })
}
