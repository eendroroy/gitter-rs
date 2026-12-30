use super::fetch::{Fetch, fetch};
use crate::cli::command_line::RepoArgs;
use crate::contract::{Selection, Stop};
use crate::eprintln;
use crate::failed::last_failed;
use crate::meta::store;
use crate::placeholder::processor::{needed_for, unknown_placeholders};
use crate::print_warn;
use crate::repository::needed::Needed;
use crate::repository::properties::shown_path;
use crate::style::tip;
use crate::workspace::find_repo_dirs::{Unopened, find_repo_dirs, open_directory};
use crate::workspace::repositories::{Labels, Repositories, Unreadable};
use std::path::{Path, PathBuf};

/// `extra` lists the properties the caller needs beyond the sort template, and beyond the info
/// template if `info` says that its line is shown. Some of them take time, such as `{_dirty_}`.
pub async fn find_repos(
    repo: &RepoArgs,
    selection: &Selection,
    info: bool,
    extra: Needed,
) -> Result<Repositories, Stop> {
    fetch_and_find_repos(repo, selection, Fetch::default(), info, extra).await
}

/// `find_repos` for a command that has `--fetch`.
pub async fn fetch_and_find_repos(
    repo: &RepoArgs,
    selection: &Selection,
    fetch: Fetch,
    info: bool,
    extra: Needed,
) -> Result<Repositories, Stop> {
    let metafile = store::resolve(&repo.directory, &None);
    let repos = find_repos_with(repo, selection, &metafile, fetch, info, extra).await?;
    for Unreadable { props, reason } in &repos.undecided {
        warn_undecided(&props.shown_repo(), reason);
    }
    Ok(repos)
}

/// Absolute path of the working directory.
pub fn directory(repo: &RepoArgs) -> Result<PathBuf, Stop> {
    open_directory(&repo.directory).map_err(Stop::failed)
}

/// Nothing is done with a repository if it is not known whether the filter matches.
pub fn warn_undecided(path: &str, reason: &str) {
    print_warn!("{path} {reason}, so the filter cannot be checked");
}

/// `fetch_and_find_repos` with the labels from another metafile than the one of the workspace.
/// Leaves it to the caller to tell which repositories are `undecided`.
pub async fn find_repos_with(
    repo: &RepoArgs,
    selection: &Selection,
    metafile: &Path,
    to_fetch: Fetch,
    info: bool,
    extra: Needed,
) -> Result<Repositories, Stop> {
    let Selection { filter, sort } = selection;
    let base_path = directory(repo)?;
    let found = find_repo_dirs(&base_path, repo.max_depth, repo.worktrees).map_err(Stop::failed)?;
    warn_unopened(&found.unopened, &base_path);
    let mut repositories = found.repositories;
    if repo.failed {
        repositories = only_failed(repositories, &base_path)?;
    }
    let display = needed_for(sort)
        | extra
        | if info { needed_for(&repo.info_template) } else { Needed::NONE };
    warn_unknown_placeholders("--sort", &repo.sort);
    let selects = filter.as_ref().is_some_and(|filter| filter.needed().has(Needed::LABELS));
    let labels = if selects || display.has(Needed::LABELS) {
        read_labels(metafile, &base_path, selects)?
    } else {
        Labels::new()
    };

    // From here on, nothing stops the command, so it can fetch.
    let fetch = |dirs: &[PathBuf]| fetch(&to_fetch, dirs, &base_path);
    let mut repos =
        Repositories::new(repositories, &base_path, filter.as_ref(), display, labels, fetch).await;
    repos.unopened = found.unopened.into_iter().map(|dir| dir.path).collect();

    repos.sort(sort, repo.reverse);
    repos.compute_lengths();
    Ok(repos)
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
