use super::{find_recorded, load, matching, no_rows, write};
use crate::cli::command_line::{MetaLabelArgs, RepoArgs};
use crate::cli::print::{Columns, Mark, Report};
use crate::contract::{Outcome, Stop};
use crate::meta::Metadata;
use crate::style::tip;
use std::path::Path;

/// Adds the labels to repositories of the metafile, or removes them if `add` is false.
pub fn label(
    repo: &RepoArgs,
    file: &Path,
    args: &MetaLabelArgs,
    add: bool,
) -> Result<Outcome, Stop> {
    match (args.repos.is_empty(), &repo.filter) {
        (true, None) => {
            let tip = tip("name them, or select them with --filter");
            return Err(Stop::refused(format!("no repositories given{tip}")));
        }
        (false, Some(_)) => {
            return Err(Stop::refused("give either repositories or --filter, not both"));
        }
        _ => {}
    }
    let labels: Vec<&str> = args.labels.split(',').collect();
    let mut data = load(file)?;
    let chosen: Vec<String> = if args.repos.is_empty() {
        matching(repo, &data.repos)?.into_iter().map(|meta| meta.path).collect()
    } else {
        let found = find_recorded(repo, &data.repos, &args.repos)?;
        found.into_iter().map(|index| data.repos[index].path.clone()).collect()
    };

    let recorded = data.repos.len();
    let mut changed: Vec<Metadata> = Vec::new();
    for meta in data.repos.iter_mut().filter(|meta| chosen.contains(&meta.path)) {
        let before = meta.labels.len();
        if add {
            meta.labels.extend(labels.iter().map(|label| label.to_string()));
            meta.labels.sort();
            meta.labels.dedup();
            meta.validate().map_err(Stop::failed)?;
        } else {
            meta.labels.retain(|label| !labels.contains(&label.as_str()));
        }
        if meta.labels.len() != before {
            changed.push(meta.clone());
        }
    }
    if !args.dry_run && !changed.is_empty() {
        write(file, &data)?;
    }

    let columns = Columns::of(repo, &changed);
    let mut report = Report::new(repo, columns, &[Mark::Update], args.dry_run);
    for meta in &changed {
        let labels = if meta.labels.is_empty() {
            "no labels".into()
        } else {
            meta.labels_text()
        };
        report.repo(Mark::Update, meta, &labels);
    }
    let none = if chosen.is_empty() {
        no_rows(recorded)
    } else {
        "The labels are up to date.".to_string()
    };
    report.summary(&none);
    Ok(Outcome::Good)
}
