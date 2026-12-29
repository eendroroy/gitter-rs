use super::fetch::{Fetch, fetch};
use super::or_exit::{
    directory_or_exit, filter_or_exit, last_failed_or_exit, repo_dirs_or_exit, sort_or_exit,
};
use crate::cli::gitter::{FetchArgs, RepoArgs};
use crate::directory::find_repo_dirs::Unopened;
use crate::eprintln;
use crate::meta::store;
use crate::placeholder::processor::{needed_for, unknown_placeholders};
use crate::repository::needed::Needed;
use crate::repository::properties::shown_path;
use crate::repository::repositories::{Labels, Repositories, Unreadable};
use crate::style::tip;
use crate::{print_error, print_warn};
use std::path::{Path, PathBuf};

/// `extra` lists the properties the caller needs beyond the sort template, and beyond the info
/// template if `info` says that its line is shown. Some of them take time, such as `{_dirty_}`.
pub async fn find_repos(repo: &RepoArgs, info: bool, extra: Needed) -> Repositories {
    fetch_and_find_repos(repo, FetchArgs::default(), info, extra).await
}

/// `find_repos` for a command that has `--fetch`.
pub async fn fetch_and_find_repos(
    repo: &RepoArgs,
    args: FetchArgs,
    info: bool,
    extra: Needed,
) -> Repositories {
    let metafile = store::resolve(&repo.directory, &None);
    let fetch = Fetch { args, ..Default::default() };
    let repos = find_repos_with(repo, &metafile, fetch, info, extra).await;
    for Unreadable { props, reason } in &repos.undecided {
        warn_undecided(&props.shown_repo(), reason);
    }
    repos
}

/// Nothing is done with a repository if it is not known whether the filter matches.
pub fn warn_undecided(path: &str, reason: &str) {
    print_warn!("{path} {reason}, so the filter cannot be checked");
}

/// `fetch_and_find_repos` with the labels from another metafile than the one of the workspace.
/// Leaves it to the caller to tell which repositories are `undecided`.
pub async fn find_repos_with(
    repo: &RepoArgs,
    metafile: &Path,
    to_fetch: Fetch,
    info: bool,
    extra: Needed,
) -> Repositories {
    let sort = sort_or_exit(repo);
    let base_path = directory_or_exit(repo);
    let filter = filter_or_exit(repo);
    let found = repo_dirs_or_exit(repo, &base_path);
    warn_unopened(&found.unopened, &base_path);
    let mut repositories = found.repositories;
    if repo.failed {
        repositories = only_failed(repositories, &base_path);
    }
    let display = needed_for(sort)
        | extra
        | if info { needed_for(&repo.info_template) } else { Needed::NONE };
    warn_unknown_placeholders("--sort", &repo.sort);
    let selects = filter.as_ref().is_some_and(|filter| filter.needed().has(Needed::LABELS));
    let labels = if selects || display.has(Needed::LABELS) {
        read_labels(metafile, &base_path, selects)
    } else {
        Labels::new()
    };

    // After all that can stop the command, and before anything is read. Not only where the filter
    // matches, as `behind:` needs what this gets.
    fetch(to_fetch, &repositories, &base_path);

    let mut repos =
        Repositories::new(repositories, &base_path, filter.as_ref(), display, labels).await;
    repos.unopened = found.unopened.into_iter().map(|dir| dir.path).collect();

    repos.sort(sort, repo.reverse);
    repos.compute_lengths();
    repos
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

/// For `--failed`. Says when the last command failed, and warns about repositories that are gone.
fn only_failed(found: Vec<PathBuf>, base: &Path) -> Vec<PathBuf> {
    let failed = last_failed_or_exit(found, base);
    eprintln!("Only where a command failed on {}.", failed.time.format("%Y-%m-%d at %H:%M"));
    for path in &failed.missing {
        print_warn!("{} was not found", shown_path(path));
    }
    failed.repos
}

/// If the filter `selects` by labels, they must be known: without them, `!label:x` would match every
/// repository. Otherwise, they are only something to show.
fn read_labels(metafile: &Path, base: &Path, selects: bool) -> Labels {
    if !selects && !metafile.exists() {
        return Labels::new();
    }
    match store::load(metafile) {
        Ok(data) => data
            .repos
            .into_iter()
            .map(|meta| (base.join(&meta.path), meta.labels))
            .collect(),
        Err(e) if selects => {
            print_error!("the filter needs the labels of the metafile: {e}");
            std::process::exit(1);
        }
        Err(e) => {
            print_warn!("no labels: {e}");
            Labels::new()
        }
    }
}

/// Only for templates. In a command, such text may be meant as it is.
pub fn warn_unknown_placeholders(option: &str, template: &str) {
    let unknown = unknown_placeholders(template);
    if !unknown.is_empty() {
        let word = if unknown.len() == 1 { "placeholder" } else { "placeholders" };
        let tip = tip("see `gitter help placeholders`");
        print_warn!("unknown {word} {} in {option}{tip}", unknown.join(", "));
    }
}

/// Says why there is nothing to show or to run in, which would otherwise look like success.
pub fn note_if_none(repo: &RepoArgs, repos: &Repositories) {
    if !repos.props.is_empty() || !repos.unreadable.is_empty() {
        return;
    }
    if repo.failed && repos.total == 0 {
        eprintln!("None of the repositories in which a command failed was found.");
        return;
    }
    if repos.total > 0 {
        eprintln!("No repositories match the filter ({} found).", repos.total);
        return;
    }
    let place = if repo.directory == Path::new(".") {
        "the current directory".to_string()
    } else {
        repo.directory.display().to_string()
    };
    eprintln!("No repositories found in {place} (--max-depth {}).", repo.max_depth);
}
