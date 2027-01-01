use super::fetch::fetch;
use crate::contract::{Found, Search, Selection, Stop};
use crate::eprintln;
use crate::failed::last_failed;
use crate::meta::store;
use crate::placeholder::processor::needed_for;
use crate::print::{warn_unknown_age, warn_unknown_placeholders};
use crate::print_warn;
use crate::repository::needed::Needed;
use crate::repository::properties::shown_path;
use crate::style::tip;
use crate::workspace::find_repo_dirs::{Unopened, find_repo_dirs, open_directory};
use crate::workspace::repositories::{Labels, Repositories};
use std::path::{Path, PathBuf};

/// Finds the repositories. It leaves it to the caller to tell which of them are `undecided`.
pub async fn find_repos(search: Search) -> Result<Found, Stop> {
    let Selection { filter, sort, reverse } = &search.selection;
    let base_path = open_directory(&search.directory).map_err(Stop::failed)?;
    let found = find_repo_dirs(&base_path, search.max_depth, search.worktrees);
    let found = found.map_err(Stop::failed)?;
    warn_unopened(&found.unopened, &base_path);
    let mut repositories = found.repositories;
    if search.failed {
        repositories = only_failed(repositories, &base_path)?;
    }
    let display = needed_for(sort) | search.needed;
    warn_unknown_placeholders("--sort", sort);
    let selects = filter.as_ref().is_some_and(|filter| filter.needed().has(Needed::LABELS));
    let labels = if selects || display.has(Needed::LABELS) {
        let metafile = store::resolve(&search.directory, &search.metafile);
        read_labels(&metafile, &base_path, selects)?
    } else {
        Labels::new()
    };

    // From here on, nothing stops the command, so it can fetch.
    let fetch = |dirs: &[PathBuf]| fetch(&search.fetch, dirs, &base_path);
    let mut repos =
        Repositories::new(repositories, &base_path, filter.as_ref(), display, labels, fetch).await;
    for (name, reason) in &repos.without_age {
        warn_unknown_age(name, reason);
    }
    repos.unopened = found.unopened.into_iter().map(|dir| dir.path).collect();

    repos.sort(sort, *reverse);
    repos.compute_lengths();
    Ok(Found { base: base_path, repos, search })
}

/// Only a warning, as nobody knows whether there are repositories in them.
fn warn_unopened(dirs: &[Unopened], base: &Path) {
    for (index, Unopened { path, reason }) in dirs.iter().enumerate() {
        let path = path.strip_prefix(base).unwrap_or(path);
        let is_last = index + 1 == dirs.len();
        let tip = tip("to leave out such directories, name them in .gitterignore");
        let tip = if is_last { tip } else { String::new() };
        print_warn!("{} cannot be opened: {reason}{tip}", shown_path(&path.to_string_lossy()));
    }
}

/// For `--failed`. Says when the last command failed, and warns about repositories that are gone. If
/// it is not known where one failed, the command must not run everywhere.
fn only_failed(found: Vec<PathBuf>, base: &Path) -> Result<Vec<PathBuf>, Stop> {
    let failed = last_failed(found, base).map_err(Stop::failed)?.ok_or_else(|| {
        let tip = tip("--failed is for the repositories in which the last command failed");
        Stop::failed(format!("no failed command is known in {}{tip}", base.display()))
    })?;
    eprintln!("Only where a command failed on {}.", failed.time.format("%Y-%m-%d at %H:%M"));
    for path in &failed.missing {
        print_warn!("{} was not found", shown_path(path));
    }
    Ok(failed.repos)
}

/// If the filter `selects` by labels, they must be known: without them, `!label:x` would match every
/// repository. Otherwise, they are only something to show.
fn read_labels(metafile: &Path, base: &Path, selects: bool) -> Result<Labels, Stop> {
    if !selects && !metafile.exists() {
        return Ok(Labels::new());
    }
    match store::load(metafile) {
        Ok(data) => {
            let labels = data.repos.into_iter().map(|meta| (base.join(&meta.path), meta.labels));
            Ok(labels.collect())
        }
        Err(e) if selects => {
            Err(Stop::failed(format!("the filter needs the labels of the metafile: {e}")))
        }
        Err(e) => {
            print_warn!("no labels: {e}");
            Ok(Labels::new())
        }
    }
}
