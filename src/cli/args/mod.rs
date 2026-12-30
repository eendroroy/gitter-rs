//! The commands with their options, and the values that they take. Only types: other parts of the
//! program may use them.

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
use clap::Subcommand;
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

#[derive(Subcommand, Debug)]
pub enum GitterCommand {
    /// List repositories
    #[command(visible_aliases = ["ls", "l"])]
    List(ListArgs),

    /// Run a git command in each repository
    #[command(visible_alias = "g")]
    Git(GitArgs),

    /// Run an arbitrary program in each repository
    #[command(visible_alias = "e", override_usage = "gitter exec [OPTIONS] <PROGRAM> [ARGS]...")]
    Exec(ExecArgs),

    /// Evaluate a bash snippet in each repository (`bash -c`); use `script` for complex cases
    #[command(visible_alias = "b")]
    Bash(BashArgs),

    /// Run a script file in each repository
    #[command(visible_alias = "s")]
    Script(ScriptArgs),

    /// Run a command that you saved in your configuration file, or list them
    ///
    /// `gitter help config` shows where the files are and what they can have.
    Run(RunArgs),

    /// Show branches that are merged and can go, or delete them
    Tidy(TidyArgs),

    /// Record, sync and check the workspace repositories in a metafile
    Meta(MetaArgs),

    /// Generate shell completion
    #[command(alias = "completions")]
    Completion(CompletionArgs),

    /// Generate man pages
    ///
    /// Without a directory, it prints the page of `gitter` itself.
    Man(ManArgs),

    /// Explain a command or a topic, e.g. `gitter help filters`
    Help(HelpArgs),
}
