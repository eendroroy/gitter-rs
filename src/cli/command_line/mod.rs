//! Reads the command line, together with the configuration files.

pub mod args;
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
    GitterCommand, HelpArgs, HelpTopic, HowArgs, ListArgs, ManArgs, MetaAddArgs, MetaArgs,
    MetaCommand, MetaDumpArgs, MetaInitArgs, MetaLabelArgs, MetaListArgs, MetaRemoveArgs,
    MetaStatusArgs, MetaSyncArgs, OutputArgs, RepoArgs, RunArgs, ScriptArgs, Shell, TidyArgs,
    resolve_shell, shell_bin,
};
pub use check::check_saved;
use clap::Parser;
use clap::builder::Styles;
use clap::builder::styling::AnsiColor::{Blue, Cyan, Green, Red, Yellow};
use clap::builder::styling::Color::Ansi;
use clap::builder::styling::Style;
pub use command::{command, command_without_config, config};
pub use parse::{argv, receive};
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
