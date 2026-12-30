//! Finds the repositories that a command works on, the same for all commands.

mod fetch;
mod find_repos;
mod selection;

pub use fetch::Fetch;
pub use find_repos::{
    directory, fetch_and_find_repos, find_repos, find_repos_with, note_if_none, warn_undecided,
    warn_unknown_placeholders,
};
pub use selection::filter;
