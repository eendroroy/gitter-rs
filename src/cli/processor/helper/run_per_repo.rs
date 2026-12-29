use crate::STYLE;
use crate::cli::gitter::{BoolChoice, OutputArgs, RepoArgs};
use crate::cli::processor::helper::run_json::run_json;
use crate::cli::processor::helper::run_parallel::run_parallel;
use crate::cli::processor::helper::{directory_or_exit, note_if_none, warn_unknown_placeholders};
use crate::cli::processor::print::print_info_line;
use crate::cli::processor::report::{Columns, Mark, Report};
use crate::failed;
use crate::macros::cannot_print;
use crate::repository::properties::Properties;
use crate::repository::repositories::Repositories;
use crate::style::reason;
use crate::{eprintln, print_warn, println};
use std::io;
use std::process::{Command, ExitStatus, Stdio};

/// Remembers for `--failed` where a command did not succeed, also where it was skipped or could not
/// run, as the repository is `unreadable`.
pub fn save_failed(repo: &RepoArgs, repos: &Repositories, succeeded: impl Fn(usize) -> bool) {
    let results = repos.props.iter().enumerate();
    let results = results.map(|(index, props)| (props.repo_path.clone(), succeeded(index)));
    let unreadable =
        repos.unreadable.iter().map(|failure| (failure.props.repo_path.clone(), false));
    let base = directory_or_exit(repo);
    if let Err(problem) = failed::save(&base, repo.failed, results.chain(unreadable)) {
        print_warn!("{problem}");
    }
}

/// Why a command counts as failed, or `None` if it does not.
pub fn problem(status: &io::Result<ExitStatus>) -> Option<String> {
    match status {
        Ok(status) if status.success() => None,
        // `exit status: 1` or `signal: 9 (SIGKILL)`
        Ok(status) => Some(status.to_string().replacen(": ", " ", 1)),
        Err(e) if e.kind() == io::ErrorKind::TimedOut => Some(e.to_string()),
        Err(e) => Some(format!("not started: {}", reason(e))),
    }
}

/// Shared execution of commands that run once per discovered repository. `build` returns the
/// command as it is shown, and the one to run.
///
/// A failure stops the others only with `--fail-fast`. Failures are listed at the end, and the
/// process then exits with status 1. Repositories that are `unreadable` count as failed, also in a
/// dry run, but do not stop the others.
pub fn run_per_repo<F>(repo: &RepoArgs, output: &OutputArgs, repos: &Repositories, mut build: F)
where
    F: FnMut(&Properties) -> (String, Command),
{
    if output.json {
        return run_json(repo, output, repos, build);
    }
    note_if_none(repo, repos);
    let show_info = output.shows_info();
    let show_command = output.shows_command();
    if show_info {
        warn_unknown_placeholders("--info-template", &repo.info_template);
    }

    // Only between outputs of commands, and not when stdout is to hold nothing else.
    let separate = (show_info || show_command) && !output.quiet && !output.dry_run;
    let print_header = |index: usize, shown: &str| {
        if separate && index > 0 {
            println!();
        }
        if show_info {
            print_info_line(
                &repo.info_template,
                &repos.props[index],
                Some(repos.lens),
                &repo.align,
                &BoolChoice::Always,
            );
        }
        if output.dry_run || show_command {
            println!("$ {}", shown);
        }
    };

    let mut ended = 0;
    let mut failures = Vec::new();
    // Returns whether the command succeeded.
    let mut check = |index: usize, status: io::Result<ExitStatus>| {
        ended += 1;
        let Some(problem) = problem(&status) else {
            return true;
        };
        failures.push((index, problem));
        false
    };

    let mut build = |props| {
        let (shown, mut command) = build(props);
        if output.quiet {
            command.stdout(Stdio::null());
        }
        (shown, command)
    };

    // Also with a time limit: a command that waits for input, or a pager, would only run into it.
    if (output.jobs > 1 || output.timeout.is_some()) && !output.dry_run {
        let (shown, mut commands): (Vec<_>, Vec<_>) = repos.props.iter().map(build).unzip();
        if !output.quiet {
            commands.iter_mut().for_each(|command| {
                command.stdout(Stdio::piped());
            });
        }
        let jobs = output.jobs.min(commands.len());
        run_parallel(commands, jobs, output.fail_fast, output.timeout, |index, finished| {
            print_header(index, &shown[index]);
            finished.print().unwrap_or_else(|e| cannot_print(&e));
            check(index, finished.status);
        });
    } else {
        // Directly on the terminal, where commands can also ask for input.
        for (index, props) in repos.props.iter().enumerate() {
            let (shown, mut command) = build(props);
            print_header(index, &shown);
            if !output.dry_run && !check(index, command.status()) && output.fail_fast {
                break;
            }
        }
    }

    let count = repos.props.len();
    if output.dry_run && count > 0 {
        let word = if count == 1 { "repository" } else { "repositories" };
        eprintln!("{count} {word} {}", STYLE.note.apply("(dry run, nothing run)"));
    }

    if !output.dry_run {
        let succeeded =
            |index| index < ended && failures.iter().all(|(failed, _)| *failed != index);
        save_failed(repo, repos, succeeded);
    }

    if !failures.is_empty() || !repos.unreadable.is_empty() {
        let (succeeded, skipped) = (ended - failures.len(), count - ended);
        let path = |index: usize| repos.props[index].shown_repo();
        let failures = failures.into_iter().map(|(index, problem)| (path(index), problem));
        let unreadable = repos.unreadable.iter();
        let unreadable =
            unreadable.map(|failure| (failure.props.shown_repo(), failure.reason.clone()));
        let failures: Vec<_> = failures.chain(unreadable).collect();
        if separate && ended > 0 {
            eprintln!();
        }
        let columns = Columns::new(repo, failures.iter().map(|(path, _)| (path.as_str(), "")));
        let mut report = Report::new(repo, columns, &[Mark::Failed], false).on_stderr();
        if !output.dry_run {
            report.count(Mark::Ok, succeeded);
            report.count(Mark::Skip, skipped);
        }
        for (path, problem) in &failures {
            report.path(Mark::Failed, path, problem);
        }
        report.summary("");
        std::process::exit(1);
    }
}
