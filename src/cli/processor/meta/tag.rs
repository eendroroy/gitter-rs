use super::remove::find_recorded;
use super::{fail, load_or_fail, matching, no_rows, write_or_fail};
use crate::cli::gitter::{MetaTagArgs, RepoArgs};
use crate::cli::processor::report::{Columns, Mark, Report};
use crate::meta::Metadata;
use crate::style::tip;
use std::path::Path;

/// Adds the tag to repositories of the metafile, or removes it if `add` is false.
pub fn tag(repo: &RepoArgs, file: &Path, args: &MetaTagArgs, add: bool) {
    let mut data = load_or_fail(file);
    let chosen: Vec<String> = match (args.repos.is_empty(), &repo.filter) {
        (true, None) => {
            fail(format!("no repositories given{}", tip("name them, or select them with --filter")))
        }
        (false, Some(_)) => fail("give either repositories or --filter, not both"),
        (true, Some(_)) => matching(repo, &data.repos).into_iter().map(|meta| meta.path).collect(),
        (false, None) => {
            let found = find_recorded(&data.repos, &args.repos);
            found.into_iter().map(|index| data.repos[index].path.clone()).collect()
        }
    };

    let recorded = data.repos.len();
    let mut changed: Vec<Metadata> = Vec::new();
    for meta in data.repos.iter_mut().filter(|meta| chosen.contains(&meta.path)) {
        if meta.tags.contains(&args.tag) == add {
            continue;
        }
        if add {
            meta.tags.push(args.tag.clone());
            meta.tags.sort();
            meta.validate().unwrap_or_else(|e| fail(e));
        } else {
            meta.tags.retain(|tag| *tag != args.tag);
        }
        changed.push(meta.clone());
    }
    if !args.dry_run && !changed.is_empty() {
        write_or_fail(file, &data);
    }

    let columns = Columns::of(repo, &changed);
    let mut report = Report::new(repo, columns, &[Mark::Update], args.dry_run);
    for meta in &changed {
        let tags = if meta.tags.is_empty() { "no tags".into() } else { meta.tags_text() };
        report.repo(Mark::Update, meta, &tags);
    }
    let none = if chosen.is_empty() {
        no_rows(recorded)
    } else {
        "The tags are up to date.".to_string()
    };
    report.summary(&none);
}
