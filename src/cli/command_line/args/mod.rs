//! The options of each command, and the values that they take.

mod bool_choice;
mod color_choice;
mod completion_args;
mod fetch_args;
mod help_args;
mod how_args;
mod list_args;
mod man_args;
mod meta_args;
mod output_args;
mod repo_args;
mod run_args;
mod script_args;
mod shell;
mod sort_parser;
mod tidy_args;

pub use bool_choice::BoolChoice;
pub use color_choice::ColorChoice;
pub use completion_args::{Completion, CompletionArgs};
pub use fetch_args::FetchArgs;
pub use help_args::{HelpArgs, HelpTopic};
pub use how_args::HowArgs;
pub use list_args::ListArgs;
pub use man_args::ManArgs;
pub use meta_args::{
    MetaAddArgs, MetaArgs, MetaCommand, MetaDumpArgs, MetaInitArgs, MetaLabelArgs, MetaListArgs,
    MetaRemoveArgs, MetaStatusArgs, MetaSyncArgs,
};
pub use output_args::OutputArgs;
pub use repo_args::RepoArgs;
pub use run_args::{BashArgs, ExecArgs, GitArgs, RunArgs};
pub use script_args::ScriptArgs;
pub use shell::{Shell, resolve_shell, shell_bin};
pub use tidy_args::TidyArgs;
