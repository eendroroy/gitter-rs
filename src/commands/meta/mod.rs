mod add;
mod clone;
mod dump;
mod init;
mod label;
mod list;
mod remove;
mod status;
mod sync;

use crate::address::without_password;
use crate::cli::args::{MetaArgs, MetaCommand, MetaStatusArgs};
use crate::contract::{Plan, Search, Stop, View};
use crate::crash::or_crashed;
use crate::meta::{MetaFile, Metadata, normalize_path, same_url, store};
use crate::print::{warn_undecided, warn_unknown_age};
use crate::print_warn;
use crate::repository::helper::{Remote, get_written_urls};
use crate::repository::open::open_if_there;
use crate::repository::properties::Properties;
use crate::repository::shown::shown_path;
use crate::style::{one_line, tip};
use crate::workspace::find_repo_dirs::open_directory;
use git2::Repository;
use std::path::Path;

pub fn meta<'a>(search: Search, view: &'a View, args: &'a MetaArgs) -> Result<Plan<'a>, Stop> {
    let file = store::resolve(&search.directory, &args.file);
    Ok(match &args.command {
        None => {
            let args = MetaStatusArgs {
                json: args.json,
                fetch: args.fetch,
            };
            status::status(search, view, file, &args)?
        }
        Some(MetaCommand::Status(a)) => status::status(search, view, file, a)?,
        Some(MetaCommand::Dump(a)) => dump::dump(search, view, file, a)?,
        Some(MetaCommand::Init(a)) => Plan::direct(async move { init::init(view, &file, a) }),
        Some(MetaCommand::Add(a)) => {
            Plan::direct(async move { add::add(&search.directory, view, &file, a) })
        }
        Some(MetaCommand::Remove(a)) => {
            Plan::direct(async move { remove::remove(&search.directory, view, &file, a) })
        }
        Some(MetaCommand::Label(a)) => {
            Plan::direct(async move { label::label(&search, view, &file, a, true) })
        }
        Some(MetaCommand::Unlabel(a)) => {
            Plan::direct(async move { label::label(&search, view, &file, a, false) })
        }
        Some(MetaCommand::List(a)) => {
            Plan::direct(async move { list::list(&search, view, &file, a) })
        }
        Some(MetaCommand::Sync(a)) => {
            Plan::direct(async move { sync::sync(&search, view, &file, a).await })
        }
    })
}

fn warn(message: impl std::fmt::Display) {
    print_warn!("{message}");
}

fn load(path: &Path) -> Result<MetaFile, Stop> {
    let data = store::load(path).map_err(Stop::failed)?;
    warn_passwords(&data);
    Ok(data)
}

/// `sync` still uses such an address, so this does not remove it.
fn warn_passwords(data: &MetaFile) {
    let with = data.repos.iter().filter(|meta| meta.shown_url() != meta.url);
    let paths: Vec<_> = with.map(|meta| shown_path(&meta.path)).collect();
    if !paths.is_empty() {
        let tip = tip(
            "`gitter meta dump` removes it. If other people can read the file, change the password",
        );
        warn(format!(
            "the metafile has a name or password in the address of {}{tip}",
            paths.join(", ")
        ));
    }
}

fn write(path: &Path, data: &MetaFile) -> Result<(), Stop> {
    store::write(path, data).map_err(Stop::failed)
}

/// The recorded repositories that match `--filter`: all of them without one. Warns about those for
/// which it cannot be checked.
fn matching(search: &Search, recorded: &[Metadata]) -> Result<Vec<Metadata>, Stop> {
    let Some(filter) = &search.selection.filter else {
        return Ok(recorded.to_vec());
    };
    let base = open_directory(&search.directory).map_err(Stop::failed)?;
    let matches = |meta: &&Metadata| {
        let path = base.join(&meta.path);
        let found = or_crashed(|| match open_if_there(&path)? {
            Some(_) => Properties::new(&path, &base, filter.needed()),
            None => Ok(not_cloned(meta)),
        });
        let mut props = match found {
            Ok(props) => props,
            Err(reason) => {
                warn_undecided(&shown_path(&meta.path), &reason);
                return false;
            }
        };
        props.labels = meta.labels.clone();
        let (matches, unknown_age) = filter.matches(&props);
        if let Some(reason) = unknown_age {
            warn_unknown_age(&props.name, reason);
        }
        matches
    };
    Ok(recorded.iter().filter(matches).cloned().collect())
}

/// The positions of the repositories that `targets` name by their path or name, in order. An
/// error if one is not clear.
fn find_recorded(
    directory: &Path,
    repos: &[Metadata],
    targets: &[String],
) -> Result<Vec<usize>, Stop> {
    let mut found = Vec::new();
    for target in targets {
        let is_absolute = Path::new(target).is_absolute();
        let wanted = if is_absolute {
            path_in_workspace(directory, target)?
        } else {
            normalize_path(target)
        };
        let mut matches: Vec<usize> =
            (0..repos.len()).filter(|&i| repos[i].path == wanted).collect();
        if matches.is_empty() && !is_absolute {
            matches = (0..repos.len()).filter(|&i| repos[i].name() == wanted).collect();
        }
        match matches.as_slice() {
            [] => return Err(Stop::failed(format!("{target} is not in the metafile"))),
            [i] => found.push(*i),
            _ => {
                let tip = tip("use the full path");
                return Err(Stop::failed(format!("{target} is ambiguous{tip}")));
            }
        }
    }
    found.sort_unstable();
    found.dedup();
    Ok(found)
}

/// An absolute path as the metafile has it, relative to the workspace. An error if it leads
/// somewhere else. The repository does not have to exist.
fn path_in_workspace(directory: &Path, target: &str) -> Result<String, Stop> {
    let base = open_directory(directory).map_err(Stop::failed)?;
    let path = Path::new(target);
    // The workspace can be behind a symbolic link. A repository that is one itself keeps its name,
    // so only the part above it is resolved first.
    let above = path
        .ancestors()
        .skip(1)
        .find_map(|above| Some(above.canonicalize().ok()?.join(path.strip_prefix(above).ok()?)));
    let candidates = [Some(path.to_path_buf()), above, path.canonicalize().ok()];
    let below = candidates.iter().flatten().find_map(|path| path.strip_prefix(&base).ok());
    match below.map(|below| normalize_path(&below.to_string_lossy())) {
        Some(below) if below.is_empty() => {
            let problem = "is the workspace itself, which the metafile cannot have";
            Err(Stop::failed(format!("{target} {problem}")))
        }
        Some(below) => Ok(below),
        None => Err(Stop::failed(format!("{target} is not in the workspace {}", base.display()))),
    }
}

/// What the metafile knows about a repository that is not there.
fn not_cloned(meta: &Metadata) -> Properties {
    let remote = Remote {
        fetch_url: meta.url.clone(),
        ..Default::default()
    };
    Properties {
        name: meta.name().to_string(),
        relative_path: meta.path[..meta.path.len() - meta.name().len()].to_string(),
        branch: meta.branch.clone().unwrap_or_default(),
        remotes: vec![remote],
        ..Default::default()
    }
}

/// Says why there are no rows, if there are `recorded` repositories in the metafile.
fn no_rows(recorded: usize) -> String {
    match recorded {
        0 => "No repositories recorded in the metafile.".to_string(),
        _ => format!("No repositories match the filter ({recorded} recorded)."),
    }
}

/// Whether the first remote, which is called `name` and has the address `actual`, has the `recorded`
/// one. Git can use another address than the configuration has, because of `url.<base>.insteadOf`.
fn has_address(repository: &Repository, name: &str, actual: &str, recorded: &str) -> bool {
    let (written, _) = get_written_urls(repository, name);
    same_url(actual, recorded) || written.is_some_and(|url| same_url(&url, recorded))
}

fn wrong_remote(actual: &str, expected: &str) -> String {
    let (actual, expected) = (&without_password(actual), &without_password(expected));
    if actual.is_empty() {
        format!("no remote, expected {expected}")
    } else {
        format!("remote is {}, expected {expected}", one_line(actual))
    }
}
