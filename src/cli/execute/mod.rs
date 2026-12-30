//! Runs a command in each repository, for `git`, `exec`, `bash` and `script`.

mod render_args;
mod run_per_repo;
mod shell_code;
mod show_json;
mod show_text;

pub use render_args::render_template_args;
pub use run_per_repo::run_per_repo;
pub use shell_code::shell_code;
