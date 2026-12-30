//! `gitter script`: runs a file as it is, or with its placeholders filled in.

mod file;
mod processed;
mod raw;

use crate::cli::command_line::{OutputArgs, RepoArgs, ScriptArgs};
use crate::contract::{Outcome, Selection, Stop};
use processed::script_processed;
use raw::script_raw;

pub async fn script(
    repo: &RepoArgs,
    selection: &Selection,
    cmd: &OutputArgs,
    args: &ScriptArgs,
) -> Result<Outcome, Stop> {
    match args.placeholder {
        true => script_processed(repo, selection, cmd, args).await,
        false => script_raw(repo, selection, cmd, args).await,
    }
}
