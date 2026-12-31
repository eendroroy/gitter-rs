use crate::cli::args::TidyArgs;
use crate::contract::{Fetch, Found, Outcome, Plan, Search, View};
use crate::crash::or_crashed;
use crate::eprintln;
use crate::print::{Columns, Mark, Report, note_if_none, warn_all_undecided};
use crate::program::{command, start};
use crate::repository::finished::{Branch, Finished, State, finished_branches};
use crate::style::{one_line, reason, show_controls, tip};
use git2::Repository;
use std::path::Path;
use std::process::Stdio;

pub fn tidy<'a>(search: Search, view: &'a View, args: &'a TidyArgs) -> Plan<'a> {
    let fetch = Fetch {
        args: args.fetch,
        ..Default::default()
    };
    let search = Search { fetch, ..search };
    Plan::search(search, move |found| Ok(tidy_found(&found, view, args)))
}

fn tidy_found(Found { search, repos, .. }: &Found, view: &View, args: &TidyArgs) -> Outcome {
    warn_all_undecided(repos);
    note_if_none(search, repos);
    if repos.props.is_empty() && repos.unreadable.is_empty() {
        return Outcome::Good;
    }

    let found: Vec<_> = repos
        .props
        .iter()
        .map(|props| {
            let finished = or_crashed(|| {
                let finished = Repository::open(&props.repo_path);
                let finished = finished.and_then(|repository| finished_branches(&repository));
                finished.map_err(|e| show_controls(e.message()))
            });
            (props.shown_repo(), props.repo_path.as_path(), finished)
        })
        .collect();
    let rows = found.iter().flat_map(|(path, _, finished)| {
        let branches = finished.iter().flat_map(|finished| &finished.branches);
        let names = branches.map(|branch| branch.name.as_str());
        // Rows without a branch.
        let other = finished.as_ref().map_or(true, |finished| !finished.unknown.is_empty());
        names.chain(other.then_some("")).map(move |name| (path.as_str(), name))
    });
    let unreadable: Vec<_> = repos
        .unreadable
        .iter()
        .map(|failure| (failure.props.shown_repo(), failure.reason.as_str()))
        .collect();
    let rows = rows.chain(unreadable.iter().map(|(path, _)| (path.as_str(), "")));
    let marks = [Mark::Delete, Mark::Keep, Mark::Skip, Mark::Failed];
    let mut report = Report::new(view, Columns::new(view, rows), &marks, !args.delete);

    let mut unknown = false;
    let mut to_delete = false;
    let mut left_out = false;
    for (path, directory, finished) in &found {
        let Finished { branches, unknown: remotes } = match finished {
            Ok(finished) => finished,
            Err(e) => {
                report.path(Mark::Failed, path, e);
                continue;
            }
        };
        for branch in branches {
            let (mark, note) = match &branch.state {
                State::Unmerged(count) => {
                    let commits = if *count == 1 { "commit" } else { "commits" };
                    (Mark::Keep, format!("upstream is gone, {count} {commits} not merged"))
                }
                State::Squashed(into) if !args.squashed => {
                    left_out = true;
                    (Mark::Keep, looks_squashed(into))
                }
                State::Merged(into) => delete_if(
                    args.delete,
                    directory,
                    branch,
                    format!("merged into {}", one_line(into)),
                ),
                State::Squashed(into) => {
                    delete_if(args.delete, directory, branch, looks_squashed(into))
                }
            };
            to_delete |= mark == Mark::Delete;
            let note = format!("{}  {note}", short(&branch.commit.to_string()));
            report.branch(mark, path, &branch.name, &note);
        }
        for remote in remotes {
            unknown = true;
            let note = format!("the default branch of {} is not known", one_line(remote));
            report.path(Mark::Skip, path, &note);
        }
    }
    for (path, reason) in &unreadable {
        report.path(Mark::Failed, path, reason);
    }

    report.summary("No finished branches.");
    if unknown {
        let text = "`git remote set-head <REMOTE> --auto` in the repository asks the remote for it";
        eprintln!("{}", tip(text).trim_start_matches('\n'));
    }
    if to_delete && !args.delete {
        let squashed = if args.squashed { "--squashed " } else { "" };
        let text = format!("`gitter tidy {squashed}--delete` deletes them");
        eprintln!("{}", tip(&text).trim_start_matches('\n'));
    }
    if left_out {
        let text = "--squashed also selects those that look squash-merged";
        eprintln!("{}", tip(text).trim_start_matches('\n'));
    }
    Outcome::of(report.has_problems())
}

/// Long enough to be the only one with this start, also in a large repository.
fn short(commit: &str) -> &str {
    &commit[..12]
}

fn looks_squashed(into: &str) -> String {
    format!("looks squash-merged into {}", one_line(into))
}

/// The row of a branch that can go, for this `reason`. Deletes it if `asked` to.
fn delete_if(asked: bool, directory: &Path, branch: &Branch, reason: String) -> (Mark, String) {
    match asked.then(|| delete(directory, branch)) {
        Some(Err(e)) => (Mark::Failed, e),
        _ => (Mark::Delete, reason),
    }
}

/// Leaves it to git, which refuses if the branch is in use after all.
fn delete(directory: &Path, branch: &Branch) -> Result<(), String> {
    let now = Repository::open(directory)
        .and_then(|r| r.refname_to_id(&format!("refs/heads/{}", branch.name)));
    if now.ok() != Some(branch.commit) {
        return Err("it has changed in the meantime".to_string());
    }
    let args = ["branch", "--quiet", "-D", "--", &branch.name];
    let mut command = command("git", args, directory);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    let output = start(&mut command, false).and_then(|(child, _running)| child.wait_with_output());
    let output = output.map_err(|e| format!("cannot run git: {}", reason(&e)))?;
    if output.status.success() {
        return Ok(());
    }
    let errors = String::from_utf8_lossy(&output.stderr);
    let error = errors.lines().next().unwrap_or("git failed");
    Err(show_controls(error.trim_start_matches("error: ")))
}
