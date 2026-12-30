//! `gitter script`: runs a file as it is, or with its placeholders filled in.

mod file;
mod processed;
mod raw;

use crate::cli::args::ScriptArgs;
use crate::contract::{Plan, Search, Stop, View};
use processed::script_processed;
use raw::script_raw;

pub fn script<'a>(search: Search, view: &View, args: &'a ScriptArgs) -> Result<Plan<'a>, Stop> {
    match args.placeholder {
        true => script_processed(search, view, args),
        false => script_raw(search, view, args),
    }
}
