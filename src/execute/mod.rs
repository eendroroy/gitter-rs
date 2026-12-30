//! Runs a command in each repository, for `git`, `exec`, `bash` and `script`.

mod run_per_repo;

pub use run_per_repo::{outcome, run_per_repo};
