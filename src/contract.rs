//! The types that the parts of the flow exchange.

use std::fmt::Display;
use std::process::ExitCode;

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
