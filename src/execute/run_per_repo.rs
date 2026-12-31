use crate::contract::{HowToRun, Outcome, Run, Show, State};
use crate::program::{Event, problem, run_parallel, start};
use crate::repository::properties::Properties;
use crate::workspace::repositories::Repositories;
use std::process::{Command, Stdio};

/// Shared execution of commands that run once per discovered repository. `build` returns the
/// command as it is shown, and the one to run. `show` prints the results, except for its `end`.
///
/// A failure stops the others only with `--fail-fast`.
pub fn run_per_repo(
    how: &HowToRun,
    repos: &Repositories,
    show: &mut dyn Show,
    build: impl FnMut(&Properties) -> (String, Command),
) -> Vec<Run> {
    let (shown, commands): (Vec<_>, Vec<_>) = repos.props.iter().map(build).unzip();
    let skipped = |shown| Run {
        shown,
        state: State::Skipped,
        is_hidden: false,
    };
    let mut runs: Vec<Run> = shown.into_iter().map(skipped).collect();
    if how.dry_run {
        runs.iter().enumerate().for_each(|(index, run)| show.header(index, &run.shown));
    } else {
        run_all(how, commands, &mut runs, show);
    }
    runs
}

/// `Problems` if a command failed. Repositories that are `unreadable` count as failed, also in a dry
/// run.
pub fn outcome(repos: &Repositories, runs: &[Run]) -> Outcome {
    let has_failed = runs.iter().any(|run| matches!(run.state, State::Failed(_)));
    Outcome::of(has_failed || !repos.unreadable.is_empty())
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

    let state = |status: &_| problem(status, how.accepted).map_or(State::Ok, State::Failed);
    let ends_all = |status: &_| how.fail_fast && problem(status, how.accepted).is_some();
    if how.captured {
        let jobs = how.jobs.min(commands.len());
        run_parallel(commands, jobs, ends_all, how.timeout, |event| match event {
            Event::Ended(index, finished) => {
                runs[index].state = state(&finished.status);
                if how.hides_empty && runs[index].succeeded() && finished.is_empty() {
                    runs[index].is_hidden = true;
                } else {
                    show.header(index, &runs[index].shown);
                    show.output(index, finished);
                }
            }
            Event::Waits { ended, index } => show.waits(ended, index),
        });
    } else {
        // Directly on the terminal, where commands can also ask for input.
        for (index, mut command) in commands.into_iter().enumerate() {
            show.header(index, &runs[index].shown);
            let status = start(&mut command, false).and_then(|(mut child, _running)| child.wait());
            runs[index].state = state(&status);
            if ends_all(&status) {
                break;
            }
        }
    }
}
