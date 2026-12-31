//! Finds branches that are no longer needed, for `gitter tidy`.

use git2::{BranchType, ErrorCode, Oid, Repository};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

pub struct Branch {
    pub name: String,
    pub commit: Oid,
    pub state: State,
}

pub enum State {
    /// All its commits are in this branch, the default one of a remote.
    Merged(String),
    /// Its upstream was deleted, and merging it into this branch, the default one of a remote, would
    /// change nothing. That is so after a squash or rebase merge, but it is no proof of one.
    Squashed(String),
    /// Its upstream was deleted, but so many commits are not in the default branch, and neither is
    /// what they change.
    Unmerged(usize),
}

/// The branches of a repository that are finished, or look like it.
#[derive(Default)]
pub struct Finished {
    pub branches: Vec<Branch>,
    /// Remotes whose default branch is not known, so that nothing can be said.
    pub unknown: Vec<String>,
}

/// The priority of the store in memory. Those of Git's own files are 1 and 2.
const FIRST: i32 = 1000;

pub fn finished_branches(repository: &Repository) -> Result<Finished, git2::Error> {
    let mut finished = Finished::default();
    let remotes = repository.remotes()?;
    let remotes: Vec<&str> = remotes.iter().flatten().collect();
    // A mirror, or the remote itself: its branches are not copies of anything.
    let is_copy = repository.references_glob("refs/remotes/*")?.next().is_some();
    if remotes.is_empty() || !is_copy {
        return Ok(finished);
    }
    // Merging can create objects. This keeps them in memory, as looking must not write anything.
    repository.odb()?.add_new_mempack_backend(FIRST)?;
    let in_use = branches_in_use(repository);

    for branch in repository.branches(Some(BranchType::Local))? {
        let (branch, _) = branch?;
        let reference = branch.get();
        let (Ok(full), Ok(name), Some(commit)) =
            (reference.name(), reference.shorthand(), reference.target())
        else {
            continue; // also a symbolic one, which is another name for a branch
        };
        if in_use.contains(full) {
            continue;
        }
        let Some(remote) = remote_of(repository, full, &remotes) else { continue };
        let Some((default, target)) = default_branch(repository, &remote) else {
            if !finished.unknown.contains(&remote) {
                finished.unknown.push(remote);
            }
            continue;
        };
        if default.strip_prefix(&format!("{remote}/")) == Some(name) {
            continue;
        }
        let state = if commit == target || repository.graph_descendant_of(target, commit)? {
            State::Merged(default)
        } else if !is_gone(repository, full) {
            continue; // work in progress
        } else if adds_nothing(repository, commit, target).unwrap_or(false) {
            State::Squashed(default)
        } else {
            let mut walk = repository.revwalk()?;
            walk.push(commit)?;
            walk.hide(target)?;
            State::Unmerged(walk.count())
        };
        finished.branches.push(Branch {
            name: name.to_string(),
            commit,
            state,
        });
    }
    finished.branches.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(finished)
}

/// The full names of the branches that a working tree is on, also one of a linked worktree whose
/// directory is not there now, and in the middle of a rebase or bisect.
fn branches_in_use(repository: &Repository) -> HashSet<String> {
    let common = repository.commondir();
    let worktrees = fs::read_dir(common.join("worktrees")).into_iter().flatten().flatten();
    let mut names = names_in(common);
    names.extend(worktrees.flat_map(|worktree| names_in(&worktree.path())));
    names
}

fn names_in(directory: &Path) -> HashSet<String> {
    ["HEAD", "rebase-merge/head-name", "rebase-apply/head-name", "BISECT_START"]
        .iter()
        .filter_map(|file| fs::read_to_string(directory.join(file)).ok())
        .map(|text| {
            let name = text.trim().trim_start_matches("ref: ");
            // `BISECT_START` has the short name.
            if name.starts_with("refs/") {
                name.to_string()
            } else {
                format!("refs/heads/{name}")
            }
        })
        .collect()
}

/// The remote that the branch follows, or else the usual one.
fn remote_of(repository: &Repository, branch: &str, remotes: &[&str]) -> Option<String> {
    let own = repository.branch_upstream_remote(branch).ok();
    let own = own.as_ref().and_then(|name| name.as_str().ok());
    let usual = || match remotes {
        [only] => Some(*only),
        _ => remotes.iter().copied().find(|name| *name == "origin"),
    };
    own.filter(|name| remotes.contains(name)).or_else(usual).map(str::to_string)
}

/// The default branch of the remote, such as `origin/main`, and its commit.
fn default_branch(repository: &Repository, remote: &str) -> Option<(String, Oid)> {
    let head = repository.find_reference(&format!("refs/remotes/{remote}/HEAD")).ok()?;
    let default = head.resolve().ok()?;
    let name = default.name().ok()?.strip_prefix("refs/remotes/")?.to_string();
    Some((name, default.target()?))
}

/// Whether merging `commit` into `target` would change nothing, so that its work is there already. An
/// error means that nobody knows, for example because a partial clone lacks an object.
fn adds_nothing(repository: &Repository, commit: Oid, target: Oid) -> Result<bool, git2::Error> {
    let base = repository.find_commit(repository.merge_base(commit, target)?)?;
    let (branch, default) = (repository.find_commit(commit)?, repository.find_commit(target)?);
    if branch.tree_id() == base.tree_id() {
        return Ok(false); // work that was taken back on the branch, and is only in its history
    }
    let mut merged = repository.merge_commits(&default, &branch, None)?;
    Ok(!merged.has_conflicts() && merged.write_tree_to(repository)? == default.tree_id())
}

fn is_gone(repository: &Repository, branch: &str) -> bool {
    repository.branch_upstream_name(branch).is_ok_and(|upstream| {
        let found = upstream.as_str().map(|name| repository.find_reference(name));
        matches!(found, Ok(Err(e)) if e.code() == ErrorCode::NotFound)
    })
}
