use super::{load, matching, no_rows};
use crate::STYLE;
use crate::cli::command_line::MetaListArgs;
use crate::cli::print::Columns;
use crate::contract::{Outcome, Search, Stop, View};
use crate::repository::properties::or_missing;
use crate::style::{display_width, padding};
use crate::{eprintln, println};
use serde_json::json;
use std::path::Path;

pub fn list(
    search: &Search,
    view: &View,
    file: &Path,
    args: &MetaListArgs,
) -> Result<Outcome, Stop> {
    let recorded = load(file)?.repos;
    let repos = matching(search, &recorded)?;
    if args.json {
        let all = repos.iter().map(|meta| {
            json!({
                "path": meta.path,
                "url": meta.shown_url(),
                "branch": meta.branch,
                "labels": meta.labels,
                "clone": meta.clone_kind,
            })
        });
        println!("{:#}", all.collect::<serde_json::Value>());
        return Ok(Outcome::Good);
    }
    if repos.is_empty() {
        eprintln!("{}", no_rows(recorded.len()));
        return Ok(Outcome::Good);
    }
    let columns = Columns::of(view, &repos);
    // As in info lines, a column that is empty in every row is left out.
    let has_labels = repos.iter().any(|meta| !meta.labels.is_empty());
    let urls = repos.iter().map(|meta| display_width(&meta.shown_url()));
    let width = if view.align { urls.max().unwrap_or(0) } else { 0 };
    for meta in &repos {
        let url = meta.shown_url();
        let mut note = STYLE.remote_fetch.apply(&url);
        if has_labels {
            let labels = if meta.labels.is_empty() {
                STYLE.missing.apply(or_missing(""))
            } else {
                STYLE.labels.apply(&meta.labels.join(" "))
            };
            note += &format!("{}  {labels}", padding(&url, width));
        }
        println!("{}", columns.line(meta, &note));
    }
    Ok(Outcome::Good)
}
