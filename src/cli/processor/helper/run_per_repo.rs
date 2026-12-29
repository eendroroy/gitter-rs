use super::directory_or_exit;
use super::run_parallel::{Finished, run_parallel};
use super::show_json::ShowJson;
use super::show_text::ShowText;
use crate::cli::gitter::{OutputArgs, RepoArgs};
use crate::failed;
use crate::print_warn;
use crate::repository::properties::Properties;
use crate::repository::repositories::Repositories;
use crate::stop::start;
use crate::style::reason;
use std::io;
use std::process::{Command, ExitStatus, Stdio};

/// The command in one repository.
pub struct Run {
    /// As people see it.
    pub shown: String,
    pub state: State,
}

impl Run {
    pub fn succeeded(&self) -> bool {
        matches!(self.state, State::Ok)
    }
}

pub enum State {
    Ok,
    /// With the reason.
    Failed(String),
    /// It did not run, because of `--fail-fast` or `--dry-run`.
    Skipped,
}

/// How the results look. Whatever they look like, `run_per_repo` decides what runs, what counts as
/// failed, and the exit status.
pub trait Show {
    /// Right before a command writes to the terminal, or before its `output`. In a dry run, for all
    /// commands.
    fn header(&mut self, index: usize, shown: &str);

    /// What a command printed, if it did not write to the terminal. In the order of the
    /// repositories.
    fn output(&mut self, index: usize, finished: Finished);

    /// Once, after all others, with a run for each repository that can be read.
    fn end(&mut self, runs: &[Run]);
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
/// A failure stops the others only with `--fail-fast`. If there is one, the process exits with
/// status 1 at the end. Repositories that are `unreadable` count as failed, also in a dry run, but
/// do not stop the others.
pub fn run_per_repo(
    repo: &RepoArgs,
    output: &OutputArgs,
    repos: &Repositories,
    build: impl FnMut(&Properties) -> (String, Command),
) {
    let mut show: Box<dyn Show> = if output.json {
        Box::new(ShowJson::new(repos, output.dry_run, output.quiet))
    } else {
        Box::new(ShowText::new(repo, output, repos))
    };

    let (shown, commands): (Vec<_>, Vec<_>) = repos.props.iter().map(build).unzip();
    let skipped = |shown| Run { shown, state: State::Skipped };
    let mut runs: Vec<Run> = shown.into_iter().map(skipped).collect();
    if output.dry_run {
        runs.iter().enumerate().for_each(|(index, run)| show.header(index, &run.shown));
    } else {
        run_all(output, commands, &mut runs, show.as_mut());
        save_failed(repo, repos, &runs);
    }
    show.end(&runs);

    let has_failed = runs.iter().any(|run| matches!(run.state, State::Failed(_)));
    if has_failed || !repos.unreadable.is_empty() {
        std::process::exit(1);
    }
}

/// Runs the commands, and sets the state of their `runs`.
fn run_all(output: &OutputArgs, mut commands: Vec<Command>, runs: &mut [Run], show: &mut dyn Show) {
    // Also with a time limit: a command that waits for input, or a pager, would only run into it.
    let is_captured = output.json || output.jobs > 1 || output.timeout.is_some();
    for command in &mut commands {
        if output.quiet {
            command.stdout(Stdio::null());
        } else if is_captured {
            command.stdout(Stdio::piped());
        }
    }

    if is_captured {
        let jobs = output.jobs.min(commands.len());
        run_parallel(commands, jobs, output.fail_fast, output.timeout, |index, finished| {
            runs[index].state = state(&finished.status);
            show.header(index, &runs[index].shown);
            show.output(index, finished);
        });
    } else {
        // Directly on the terminal, where commands can also ask for input.
        for (index, mut command) in commands.into_iter().enumerate() {
            show.header(index, &runs[index].shown);
            let status = start(&mut command, false).and_then(|(mut child, _running)| child.wait());
            runs[index].state = state(&status);
            if output.fail_fast && !runs[index].succeeded() {
                break;
            }
        }
    }
}

fn state(status: &io::Result<ExitStatus>) -> State {
    problem(status).map_or(State::Ok, State::Failed)
}

/// Remembers for `--failed` where a command did not succeed, also where it was skipped or could not
/// run, as the repository is `unreadable`.
fn save_failed(repo: &RepoArgs, repos: &Repositories, runs: &[Run]) {
    let results = repos.props.iter().zip(runs);
    let results = results.map(|(props, run)| (props.repo_path.clone(), run.succeeded()));
    let unreadable =
        repos.unreadable.iter().map(|failure| (failure.props.repo_path.clone(), false));
    let base = directory_or_exit(repo);
    if let Err(problem) = failed::save(&base, repo.failed, results.chain(unreadable)) {
        print_warn!("{problem}");
    }
}
