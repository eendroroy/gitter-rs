use super::{fail, load_or_fail, write_or_fail};
use crate::STYLE;
use crate::cli::gitter::{MetaRemoveArgs, RepoArgs};
use crate::cli::processor::report::{Columns, Mark, Report};
use crate::directory::find_repo_dirs::open_directory;
use crate::meta::{Metadata, normalize_path};
use crate::style::tip;
use std::path::Path;

pub fn remove(repo: &RepoArgs, file: &Path, args: &MetaRemoveArgs) {
    let mut data = load_or_fail(file);

    let doomed = find_recorded(repo, &data.repos, &args.repos);
    let removed: Vec<_> = doomed.iter().rev().map(|&i| data.repos.remove(i)).collect();
    if !args.dry_run {
        write_or_fail(file, &data);
    }

    let mut report = Report::new(repo, Columns::of(repo, &removed), &[Mark::Remove], args.dry_run);
    for meta in removed.iter().rev() {
        report.repo(Mark::Remove, meta, &STYLE.remote_fetch.apply(&meta.url));
    }
    report.summary("");
}

/// The positions of the repositories that `targets` name by their path or name, in order; exits
/// with a message if one is not clear.
pub fn find_recorded(repo: &RepoArgs, repos: &[Metadata], targets: &[String]) -> Vec<usize> {
    let mut found = Vec::new();
    for target in targets {
        let is_absolute = Path::new(target).is_absolute();
        let wanted = if is_absolute {
            path_in_workspace(&repo.directory, target)
        } else {
            normalize_path(target)
        };
        let mut matches: Vec<usize> =
            (0..repos.len()).filter(|&i| repos[i].path == wanted).collect();
        if matches.is_empty() && !is_absolute {
            matches = (0..repos.len()).filter(|&i| repos[i].name() == wanted).collect();
        }
        match matches.as_slice() {
            [] => fail(format!("{target} is not in the metafile")),
            [i] => found.push(*i),
            _ => fail(format!("{target} is ambiguous{}", tip("use the full path"))),
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

/// An absolute path as the metafile has it, relative to the workspace; exits with a message if it
/// leads somewhere else. The repository does not have to exist.
fn path_in_workspace(directory: &Path, target: &str) -> String {
    let base = open_directory(directory);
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
            fail(format!("{target} is the workspace itself, which the metafile cannot have"))
        }
        Some(below) => below,
        None => fail(format!("{target} is not in the workspace {}", base.display())),
    }
}
