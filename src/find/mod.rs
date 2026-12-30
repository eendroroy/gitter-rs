//! Finds the repositories that a command works on, the same for all commands.

mod fetch;
mod find_repos;

pub use find_repos::find_repos;
