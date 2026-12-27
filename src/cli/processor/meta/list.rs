use super::{NO_REPOS, load_or_fail};
use crate::STYLE;
use crate::cli::gitter::{MetaListArgs, RepoArgs};
use crate::cli::processor::report::Columns;
use anstream::{eprintln, println};
use serde_json::json;
use std::path::Path;

pub fn list(repo: &RepoArgs, file: &Path, args: &MetaListArgs) {
    let repos = load_or_fail(file).repos;
    if args.json {
        println!("{:#}", json!(repos));
        return;
    }
    if repos.is_empty() {
        eprintln!("{NO_REPOS}");
        return;
    }
    let columns = Columns::of(repo, &repos);
    for meta in &repos {
        println!("{}", columns.line(meta, &STYLE.remote_fetch.apply(&meta.url)));
    }
}
