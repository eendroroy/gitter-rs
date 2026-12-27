use super::{load_or_fail, matching, no_rows};
use crate::STYLE;
use crate::cli::gitter::{MetaListArgs, RepoArgs};
use crate::cli::processor::report::Columns;
use anstream::{eprintln, println};
use serde_json::json;
use std::path::Path;

pub fn list(repo: &RepoArgs, file: &Path, args: &MetaListArgs) {
    let recorded = load_or_fail(file).repos;
    let repos = matching(repo, &recorded);
    if args.json {
        println!("{:#}", json!(repos));
        return;
    }
    if repos.is_empty() {
        eprintln!("{}", no_rows(recorded.len()));
        return;
    }
    let columns = Columns::of(repo, &repos);
    for meta in &repos {
        println!("{}", columns.line(meta, &STYLE.remote_fetch.apply(&meta.url)));
    }
}
