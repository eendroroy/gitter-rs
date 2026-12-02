mod add;
mod dump;
mod init;
mod list;
mod plan;
mod remove;
mod status;
mod sync;

use crate::cli::gitter::{MetaArgs, MetaCommand, RepoArgs};
use crate::meta::{MetaFile, store};
use crate::style::{ERROR, WARN};
use std::path::{Path, PathBuf};

pub async fn meta(repo: &RepoArgs, args: &MetaArgs) {
    match &args.command {
        MetaCommand::Init(a) => init::init(repo, &args.file.file, a),
        MetaCommand::Add(a) => add::add(repo, &args.file.file, a),
        MetaCommand::Remove(a) => remove::remove(repo, &args.file.file, a),
        MetaCommand::Dump(a) => dump::dump(repo, &args.file.file, a).await,
        MetaCommand::Sync(a) => sync::sync(repo, &args.file.file, a).await,
        MetaCommand::Status(a) => status::status(repo, &args.file.file, a).await,
        MetaCommand::List(a) => list::list(repo, &args.file.file, a),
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

fn resolve_file(repo: &RepoArgs, root: &Option<PathBuf>, local: &Option<PathBuf>) -> PathBuf {
    let file = local.clone().or_else(|| root.clone());
    store::resolve(&repo.directory, &file)
}
