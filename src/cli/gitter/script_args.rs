use crate::cli::gitter::{HowArgs, Shell};
use clap::{Args, ValueHint};
use std::path::PathBuf;

#[derive(Args, Debug)]
pub struct ScriptArgs {
    #[command(flatten)]
    pub how: HowArgs,

    /// Path to the script
    #[arg(value_hint = ValueHint::FilePath)]
    pub path: PathBuf,

    // Only after `--`, as options after the path are for gitter: `script task.sh -P`.
    /// Arguments for the script (placeholders allowed)
    #[arg(last = true, value_hint = ValueHint::Other)]
    pub args: Vec<String>,

    /// Shell to run the script with (defaults to $SHELL)
    #[arg(short = 'S', long, value_enum)]
    pub shell: Option<Shell>,

    /// Process placeholders inside the script
    #[arg(short = 'P', long)]
    pub placeholder: bool,
}
