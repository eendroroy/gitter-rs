//! Finds the repositories that a command works on, the same for all commands.

mod fetch;
mod find_repos;

pub use find_repos::{
    directory, find, find_repos, note_if_none, warn_undecided, warn_unknown_placeholders,
};
