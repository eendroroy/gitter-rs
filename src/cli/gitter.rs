mod attached_values;
mod bool_choice;
mod check;
mod color_choice;
mod command;
mod completion_args;
mod defaults;
mod fetch_args;
mod help_args;
mod how_args;
mod limit;
mod list_args;
mod man_args;
mod meta_args;
mod mistyped;
mod output_args;
mod repo_args;
mod run_args;
mod saved;
mod script_args;
mod shell;
mod sort_parser;
mod tidy_args;
mod unused;

use clap::builder::Styles;
use clap::builder::styling::AnsiColor::{Blue, Cyan, Green, Red, Yellow};
use clap::builder::styling::Color::Ansi;
use clap::builder::styling::Style;
use clap::{Parser, Subcommand};

pub use attached_values::{argv, parse_args};
pub use bool_choice::BoolChoice;
pub use check::{check_saved, check_template, first_line};
pub use color_choice::ColorChoice;
pub use command::{command, command_without_config};
pub use completion_args::{Completion, CompletionArgs};
pub use fetch_args::FetchArgs;
pub use help_args::{HelpArgs, HelpTopic};
pub use how_args::HowArgs;
pub use limit::Limit;
pub use list_args::ListArgs;
pub use man_args::ManArgs;
pub use meta_args::{
    MetaAddArgs, MetaArgs, MetaCommand, MetaDumpArgs, MetaInitArgs, MetaLabelArgs, MetaListArgs,
    MetaRemoveArgs, MetaStatusArgs, MetaSyncArgs,
};
pub use mistyped::reject_mistyped;
pub use output_args::OutputArgs;
pub use repo_args::RepoArgs;
pub use run_args::{BashArgs, ExecArgs, GitArgs, RunArgs};
pub use saved::{expand, savable_options};
pub use script_args::ScriptArgs;
pub use shell::{Shell, resolve_shell, shell_bin};
pub use tidy_args::TidyArgs;

pub const CLAP_STYLE: Styles = Styles::styled()
    .header(Style::new().bold().fg_color(Some(Ansi(Green))))
    .usage(Style::new().bold().fg_color(Some(Ansi(Green))))
    .literal(Style::new().fg_color(Some(Ansi(Blue))).bold())
    .placeholder(Style::new().fg_color(Some(Ansi(Cyan))))
    .error(Style::new().fg_color(Some(Ansi(Red))).bold())
    .valid(Style::new().fg_color(Some(Ansi(Green))))
    .invalid(Style::new().fg_color(Some(Ansi(Yellow))));

#[derive(Parser, Debug)]
#[command(
    name = "gitter",
    version,
    about,
    disable_help_subcommand = true,
    arg_required_else_help = true,
    override_usage = "gitter [OPTIONS] <COMMAND>\n       gitter [OPTIONS] <GIT_ARGS>...",
    subcommand_precedence_over_arg = true,
    styles = CLAP_STYLE,
    max_term_width = 150
)]
pub struct Gitter {
    #[command(flatten, next_help_heading = "Common Options")]
    pub repo: RepoArgs,

    #[command(flatten, next_help_heading = "Common Options")]
    pub output: OutputArgs,

    #[command(flatten, next_help_heading = "Common Options")]
    pub how: HowArgs,

    #[command(subcommand)]
    pub command: Option<GitterCommand>,

    /// Without a subcommand, arguments are run as `git <GIT_ARGS>`
    #[arg(
        value_name = "GIT_ARGS",
        help_heading = "Arguments",
        trailing_var_arg = true,
        allow_hyphen_values = true,
        value_hint = clap::ValueHint::Other
    )]
    pub git_args: Vec<String>,
}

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
