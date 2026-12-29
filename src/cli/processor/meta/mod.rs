mod add;
mod clone;
mod dump;
mod init;
mod label;
mod list;
mod remove;
mod status;
mod sync;

use crate::cli::gitter::{MetaArgs, MetaCommand, MetaStatusArgs, RepoArgs};
use crate::cli::processor::helper::warn_undecided;
use crate::directory::find_repo_dirs::open_directory;
use crate::eprintln;
use crate::meta::{MetaFile, Metadata, store};
use crate::repository::filter_repositories::parse_filter;
use crate::repository::helper::Remote;
use crate::repository::open::open_if_there;
use crate::repository::repositories::{Properties, shown_path};
use crate::style::{ERROR, WARN, one_line};
use std::path::Path;

pub async fn meta(repo: &RepoArgs, args: &MetaArgs) {
    let file = &store::resolve(&repo.directory, &args.file);
    match &args.command {
        None => {
            status::status(
                repo,
                file,
                &MetaStatusArgs {
                    json: args.json,
                    fetch: args.fetch,
                },
            )
            .await
        }
        Some(MetaCommand::Init(a)) => init::init(repo, file, a),
        Some(MetaCommand::Add(a)) => add::add(repo, file, a),
        Some(MetaCommand::Remove(a)) => remove::remove(repo, file, a),
        Some(MetaCommand::Label(a)) => label::label(repo, file, a, true),
        Some(MetaCommand::Unlabel(a)) => label::label(repo, file, a, false),
        Some(MetaCommand::Dump(a)) => dump::dump(repo, file, a).await,
        Some(MetaCommand::Sync(a)) => sync::sync(repo, file, a).await,
        Some(MetaCommand::Status(a)) => status::status(repo, file, a).await,
        Some(MetaCommand::List(a)) => list::list(repo, file, a),
    }
}

fn fail(message: impl std::fmt::Display) -> ! {
    eprintln!("{}{}", *ERROR, message);
    std::process::exit(1)
}

/// `fail` for options that do not fit together, before anything is read or done.
fn refuse(message: impl std::fmt::Display) -> ! {
    eprintln!("{}{}", *ERROR, message);
    std::process::exit(2)
}

fn warn(message: impl std::fmt::Display) {
    eprintln!("{}{}", *WARN, message);
}

fn load_or_fail(path: &Path) -> MetaFile {
    store::load(path).unwrap_or_else(|e| fail(e))
}

fn write_or_fail(path: &Path, data: &MetaFile) {
    store::write(path, data).unwrap_or_else(|e| fail(e))
}

/// The recorded repositories that match `--filter`: all of them without one. Warns about those for
/// which it cannot be checked.
fn matching(repo: &RepoArgs, recorded: &[Metadata]) -> Vec<Metadata> {
    let Some(filter) = repo.filter.as_deref().map(parse_filter) else {
        return recorded.to_vec();
    };
    let base = open_directory(&repo.directory);
    let matches = |meta: &&Metadata| {
        let path = base.join(&meta.path);
        let found = open_if_there(&path).and_then(|found| match found {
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
        filter.matches(&props)
    };
    recorded.iter().filter(matches).cloned().collect()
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

fn wrong_remote(actual: &str, expected: &str) -> String {
    if actual.is_empty() {
        format!("no remote, expected {expected}")
    } else {
        format!("remote is {}, expected {expected}", one_line(actual))
    }
}
