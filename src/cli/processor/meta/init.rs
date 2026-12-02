use super::{fail, resolve_file, write_or_fail};
use crate::cli::gitter::{MetaInitArgs, RepoArgs};
use crate::meta::MetaFile;
use std::path::PathBuf;

pub fn init(repo: &RepoArgs, root_file: &Option<PathBuf>, args: &MetaInitArgs) {
    let path = resolve_file(repo, root_file, &args.file.file);
    if path.exists() && !args.force {
        fail(format!("{} already exists (use --force to overwrite)", path.display()));
    }

    println!("== {}", path.display());
    if !args.dry_run {
        write_or_fail(&path, &MetaFile::default());
    }
}
