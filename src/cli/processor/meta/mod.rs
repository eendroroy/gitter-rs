mod add;
mod clone;
mod dump;
mod init;
mod list;
mod remove;
mod report;
mod status;
mod sync;

use crate::cli::gitter::{MetaArgs, MetaCommand, MetaStatusArgs, RepoArgs};
use crate::meta::{MetaFile, store};
use crate::style::{ERROR, WARN};
use anstream::eprintln;
use std::path::Path;

const NO_REPOS: &str = "No repositories recorded in the metafile.";

pub async fn meta(repo: &RepoArgs, args: &MetaArgs) {
    let file = &store::resolve(&repo.directory, &args.file);
    match &args.command {
        None => status::status(repo, file, &MetaStatusArgs::default()).await,
        Some(MetaCommand::Init(a)) => init::init(repo, file, a),
        Some(MetaCommand::Add(a)) => add::add(repo, file, a),
        Some(MetaCommand::Remove(a)) => remove::remove(repo, file, a),
        Some(MetaCommand::Dump(a)) => dump::dump(repo, file, a).await,
        Some(MetaCommand::Sync(a)) => sync::sync(repo, file, a).await,
        Some(MetaCommand::Status(a)) => status::status(repo, file, a).await,
        Some(MetaCommand::List(a)) => list::list(repo, file, a),
    }
}

fn fail(message: impl std::fmt::Display) -> ! {
    eprintln!("{}{}", *ERROR, message);
    std::process::exit(1)
}

fn warn(message: impl std::fmt::Display) {
    eprintln!("{}{}", *WARN, message);
}

fn load_or_fail(path: &Path) -> MetaFile {
    store::load(path).unwrap_or_else(|e| fail(e))
}

fn write_or_fail(path: &Path, data: &MetaFile) {
    store::write(path, data).unwrap_or_else(|e| fail(e))
}

fn wrong_remote(actual: &str, expected: &str) -> String {
    if actual.is_empty() {
        format!("no remote, expected {expected}")
    } else {
        format!("remote is {actual}, expected {expected}")
    }
}
