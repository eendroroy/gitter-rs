//! Reads the command line, together with the configuration files.

mod args;
mod attached_values;
mod check;
mod command;
mod defaults;
mod mistyped;
mod parse;
mod saved;
mod unused;

pub use args::{
    BashArgs, BoolChoice, ColorChoice, Completion, CompletionArgs, ExecArgs, FetchArgs, GitArgs,
    HelpArgs, HelpTopic, HowArgs, ListArgs, ManArgs, MetaAddArgs, MetaArgs, MetaCommand,
    MetaDumpArgs, MetaInitArgs, MetaLabelArgs, MetaListArgs, MetaRemoveArgs, MetaStatusArgs,
    MetaSyncArgs, OutputArgs, RepoArgs, RunArgs, ScriptArgs, Shell, TidyArgs, resolve_shell,
    shell_bin,
};
pub use check::check_saved;
use clap::builder::Styles;
use clap::builder::styling::AnsiColor::{Blue, Cyan, Green, Red, Yellow};
use clap::builder::styling::Color::Ansi;
use clap::builder::styling::Style;
use clap::{Parser, Subcommand};
pub use command::{command, command_without_config, config};
pub use parse::{argv, chosen_command, parse_args};
pub use saved::{expand, savable_options};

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
