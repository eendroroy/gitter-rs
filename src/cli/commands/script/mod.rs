//! `gitter script`: runs a file as it is, or with its placeholders filled in.

mod file;
mod processed;
mod raw;

use crate::cli::command_line::ScriptArgs;
use crate::contract::{HowToRun, Outcome, Search, Stop, View};
use processed::script_processed;
use raw::script_raw;

pub async fn script(
    search: Search,
    view: &View,
    how: &HowToRun,
    args: &ScriptArgs,
) -> Result<Outcome, Stop> {
    match args.placeholder {
        true => script_processed(search, view, how, args).await,
        false => script_raw(search, view, how, args).await,
    }
}
