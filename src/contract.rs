//! The types that the parts of the flow exchange.

use crate::cli::args::{FetchArgs, GitterCommand, HowArgs, OutputArgs, RepoArgs};
use crate::program::{Finished, Limit};
use crate::repository::needed::Needed;
use crate::workspace::filter::Filter;
use std::fmt::Display;
use std::path::PathBuf;
use std::process::ExitCode;

/// What the user wants, as it was given.
pub struct Request {
    pub command: GitterCommand,
    pub repo: RepoArgs,
    pub output: OutputArgs,
    pub how: HowArgs,
    /// Whether a `--` came before the program of `gitter exec`. Another one after the program then
    /// belongs to it.
    pub escaped: bool,
}

/// A request without mistakes, as far as it can tell by itself. Each part of the program gets only
/// what it needs of it.
pub struct Checked {
    pub command: GitterCommand,
    pub search: Search,
    pub view: View,
    pub how: HowToRun,
    /// As in `Request`.
    pub escaped: bool,
}

/// Where to look for repositories, and what to do with those that are found. The command adds what
/// it needs to know about them, and what to fetch.
pub struct Search {
    pub directory: PathBuf,
    pub max_depth: usize,
    /// Also linked worktrees.
    pub worktrees: bool,
    /// Only those in which the last command failed.
    pub failed: bool,
    pub selection: Selection,
    /// The metafile with the labels, if it is not the one of the directory.
    pub metafile: Option<PathBuf>,
    /// The details that the command reads. Some of them take time, such as `{_dirty_}`. Those for
    /// the filter and the sort order are read anyway.
    pub needed: Needed,
    pub fetch: Fetch,
}

/// Which repositories to take, and in which order. Empty if the command has no use for that.
#[derive(Default)]
pub struct Selection {
    pub filter: Option<Filter>,
    /// The template to sort by.
    pub sort: String,
    pub reverse: bool,
}

/// What to fetch before anything is read. By default, nothing.
#[derive(Default)]
pub struct Fetch {
    pub args: FetchArgs,
    /// Without the note that it fetches, for `--json`.
    pub quiet: bool,
    /// Repositories that the search may not find. Those that do not exist are left out.
    pub more: Vec<PathBuf>,
}

/// How the output looks.
pub struct View {
    /// For the line about each repository.
    pub template: String,
    /// Whether columns are aligned.
    pub align: bool,
    /// Whether the line about each repository comes before the output of a command.
    pub shows_info: bool,
    /// Whether the command itself does.
    pub shows_command: bool,
    /// The results of the commands as JSON, and nothing else.
    pub json: bool,
}

/// How to run a command in each repository.
#[derive(Clone, Copy)]
pub struct HowToRun {
    pub dry_run: bool,
    /// How many at once.
    pub jobs: usize,
    pub fail_fast: bool,
    pub timeout: Option<Limit>,
    /// Without the standard output of the commands.
    pub quiet: bool,
    /// Whether the output is collected first. Otherwise, commands use the terminal directly.
    pub captured: bool,
}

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

/// How the results look. Whatever they look like, `execute` decides what runs, what counts as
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

/// How a command ended that did its work.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Outcome {
    Good,
    /// Something failed in a repository, or a check found something. The command has said so.
    Problems,
}

impl Outcome {
    pub fn of(has_problems: bool) -> Self {
        if has_problems { Outcome::Problems } else { Outcome::Good }
    }
}

impl From<Outcome> for ExitCode {
    fn from(outcome: Outcome) -> Self {
        match outcome {
            Outcome::Good => ExitCode::SUCCESS,
            Outcome::Problems => ExitCode::FAILURE,
        }
    }
}

/// Why a command cannot go on. Only `main` prints it and ends the program.
#[derive(Debug, PartialEq)]
pub struct Stop {
    pub message: String,
    /// The exit status.
    pub status: u8,
}

impl Stop {
    /// Something is wrong with a file, a directory or a repository.
    pub fn failed(message: impl Display) -> Self {
        Stop {
            message: message.to_string(),
            status: 1,
        }
    }

    /// The command line is wrong. Nothing was done.
    pub fn refused(message: impl Display) -> Self {
        Stop {
            message: message.to_string(),
            status: 2,
        }
    }
}
