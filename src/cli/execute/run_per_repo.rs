use super::show_json::ShowJson;
use super::show_text::ShowText;
use crate::cli::find::directory;
use crate::contract::{HowToRun, Outcome, Search, Stop, View};
use crate::failed;
use crate::print_warn;
use crate::program::{Finished, problem, run_parallel, start};
use crate::repository::properties::Properties;
use crate::workspace::repositories::Repositories;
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
/// failed, and the outcome.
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

/// Shared execution of commands that run once per discovered repository. `build` returns the
/// command as it is shown, and the one to run.
///
/// A failure stops the others only with `--fail-fast`. If there is one, the outcome is `Problems`.
/// Repositories that are `unreadable` count as failed, also in a dry run, but
/// do not stop the others.
pub fn run_per_repo(
    search: &Search,
    view: &View,
    how: &HowToRun,
    repos: &Repositories,
    build: impl FnMut(&Properties) -> (String, Command),
) -> Result<Outcome, Stop> {
    let mut show: Box<dyn Show> = if view.json {
        Box::new(ShowJson::new(repos, how.dry_run, how.quiet))
    } else {
        Box::new(ShowText::new(search, view, how, repos))
    };

    let (shown, commands): (Vec<_>, Vec<_>) = repos.props.iter().map(build).unzip();
    let skipped = |shown| Run { shown, state: State::Skipped };
    let mut runs: Vec<Run> = shown.into_iter().map(skipped).collect();
    if how.dry_run {
        runs.iter().enumerate().for_each(|(index, run)| show.header(index, &run.shown));
    } else {
        run_all(how, commands, &mut runs, show.as_mut());
        save_failed(search, repos, &runs)?;
    }
    show.end(&runs);

    let has_failed = runs.iter().any(|run| matches!(run.state, State::Failed(_)));
    Ok(Outcome::of(has_failed || !repos.unreadable.is_empty()))
}

/// Runs the commands, and sets the state of their `runs`.
fn run_all(how: &HowToRun, mut commands: Vec<Command>, runs: &mut [Run], show: &mut dyn Show) {
    for command in &mut commands {
        if how.quiet {
            command.stdout(Stdio::null());
        } else if how.captured {
            command.stdout(Stdio::piped());
        }
    }

    if how.captured {
        let jobs = how.jobs.min(commands.len());
        run_parallel(commands, jobs, how.fail_fast, how.timeout, |index, finished| {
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
            if how.fail_fast && !runs[index].succeeded() {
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
fn save_failed(search: &Search, repos: &Repositories, runs: &[Run]) -> Result<(), Stop> {
    let results = repos.props.iter().zip(runs);
    let results = results.map(|(props, run)| (props.repo_path.clone(), run.succeeded()));
    let unreadable =
        repos.unreadable.iter().map(|failure| (failure.props.repo_path.clone(), false));
    let base = directory(&search.directory)?;
    if let Err(problem) = failed::save(&base, search.failed, results.chain(unreadable)) {
        print_warn!("{problem}");
    }
    Ok(())
}
