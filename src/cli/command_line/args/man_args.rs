use clap::{Args, ValueHint};
use std::path::PathBuf;

#[derive(Args, Debug)]
pub struct ManArgs {
    /// Write the pages of all commands to this directory, instead of printing one
    ///
    /// It is created if it does not exist. If it has pages that differ, nothing is written.
    #[arg(long, value_name = "DIRECTORY", value_hint = ValueHint::DirPath)]
    pub write: Option<PathBuf>,

    /// Replace pages that differ, such as those of an older version
    #[arg(long, requires = "write")]
    pub force: bool,

    /// Show what would be written, without writing it
    #[arg(short = 'n', long, requires = "write")]
    pub dry_run: bool,

    // Version 0.6.1 wrote the pages to it, so that `merge_how` can say what to use now.
    #[arg(hide = true, value_name = "DIRECTORY", value_hint = ValueHint::Other, conflicts_with = "write")]
    pub former_directory: Option<PathBuf>,
}
