use crate::cli::gitter::{BoolChoice, ColorChoice};
use clap::Args;

/// Controls what is printed around each command's output
#[derive(Args, Debug, Clone)]
pub struct OutputArgs {
    /// Show or hide the command being executed
    #[arg(short = 'c', long, value_name = "WHEN", default_value = "always", global = true)]
    pub show_command: BoolChoice,

    /// Show or hide the repository info line
    #[arg(short = 'i', long, value_name = "WHEN", default_value = "always", global = true)]
    pub show_info: BoolChoice,

    /// Hide the command's stdout
    #[arg(short, long, global = true)]
    pub quiet: bool,

    /// Color gitter's own output. `auto` colors only what goes to a terminal
    #[arg(long, value_name = "WHEN", default_value = "auto", global = true)]
    pub color: ColorChoice,

    /// Set from the `--dry-run` flag of the command being run
    #[arg(skip)]
    pub dry_run: bool,

    /// Set from the `--jobs` option of the command being run
    #[arg(skip)]
    pub jobs: usize,

    /// Set from the `--fail-fast` flag of the command being run
    #[arg(skip)]
    pub fail_fast: bool,
}
