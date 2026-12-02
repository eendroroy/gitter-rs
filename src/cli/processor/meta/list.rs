use super::{load_or_fail, resolve_file, warn};
use crate::cli::gitter::{MetaListArgs, RepoArgs};
use std::path::PathBuf;

pub fn list(repo: &RepoArgs, root_file: &Option<PathBuf>, args: &MetaListArgs) {
    let path = resolve_file(repo, root_file, &args.file.file);
    let data = load_or_fail(&path);
    if data.repos.is_empty() {
        warn("No repositories recorded in the metafile.");
        return;
    }
    for meta in &data.repos {
        println!("{}", meta);
    }
}
