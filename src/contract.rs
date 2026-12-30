//! The types that the parts of the flow exchange.

use crate::cli::command_line::args::{GitterCommand, OutputArgs, RepoArgs};
use crate::workspace::filter::Filter;
use std::fmt::Display;
use std::process::ExitCode;

/// What the user wants, as it was given.
pub struct Request {
    pub command: GitterCommand,
    pub repo: RepoArgs,
    /// Together with the options for how to run the command.
    pub output: OutputArgs,
}

/// A request without mistakes, as far as it can tell by itself.
pub struct Checked {
    pub command: GitterCommand,
    pub repo: RepoArgs,
    pub output: OutputArgs,
    pub selection: Selection,
}

/// Which repositories to take, and in which order. Empty if the command has no use for that.
#[derive(Default)]
pub struct Selection {
    pub filter: Option<Filter>,
    /// The template to sort by.
    pub sort: String,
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
