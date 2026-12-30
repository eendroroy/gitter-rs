use super::{BoolChoice, ColorChoice};
use clap::Args;

/// Controls what is printed around each command's output
#[derive(Args, Debug, Clone)]
pub struct OutputArgs {
    /// Show or hide the command that is run [default: always]
    #[arg(short = 'c', long, value_name = "WHEN", global = true)]
    pub show_command: Option<BoolChoice>,

    /// Show or hide the line about each repository [default: always]
    #[arg(short = 'i', long, value_name = "WHEN", global = true)]
    pub show_info: Option<BoolChoice>,

    /// Hide the standard output of the commands
    #[arg(short, long, global = true)]
    pub quiet: bool,

    // `parse_args` applies it, as it is needed before all arguments are parsed.
    /// Color gitter's own output
    ///
    /// `auto` colors only what goes to a terminal.
    #[arg(long, value_name = "WHEN", default_value = "auto", global = true)]
    pub color: ColorChoice,

    // `parse_args` applies it too.
    /// Ignore the defaults from the configuration files
    ///
    /// For scripts, or to turn off a flag that is on by default. Saved commands still work.
    #[arg(long, global = true)]
    #[expect(dead_code)]
    pub no_defaults: bool,
}
