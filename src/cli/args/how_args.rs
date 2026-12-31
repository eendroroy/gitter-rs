use crate::program::{Accepted, Limit};
use clap::{Args, ValueHint};

/// How `git`, `exec` and `script` go through the repositories. Not a common option: these
/// come before the command or right after it, and later ones belong to the program that is run.
#[derive(Args, Debug, Default, Clone, Copy)]
pub struct HowArgs {
    /// Show what would run, without running it
    #[arg(short = 'n', long)]
    pub dry_run: bool,

    /// Number of repositories to run in at once [default: 1]
    ///
    /// Above 1, commands get no input.
    #[arg(short, long, value_name = "N", value_hint = ValueHint::Other, value_parser = clap::value_parser!(u16).range(1..))]
    pub jobs: Option<u16>,

    /// Skip the remaining repositories after a failure
    ///
    /// Commands that already run may finish.
    #[arg(long)]
    pub fail_fast: bool,

    /// Exit statuses that count as success, besides 0, such as 1 or 1,3
    ///
    /// For commands with which a status is an answer: `git grep` ends with 1 if it finds nothing. A
    /// command that is stopped, or cannot be started, still counts as failed.
    #[arg(long, value_name = "LIST", value_hint = ValueHint::Other, value_parser = Accepted::parse)]
    pub ok_status: Option<Accepted>,

    /// Stop a command that takes longer, such as 30s or 5mi
    ///
    /// It counts as failed, and the other repositories go on. The programs that the command started
    /// are stopped too. Commands get no input, and their output appears once they have ended.
    #[arg(long, value_name = "TIME", value_hint = ValueHint::Other, value_parser = Limit::parse)]
    pub timeout: Option<Limit>,

    /// Print only what the commands print
    ///
    /// If --show-info or --show-command is also given, that one decides.
    #[arg(long)]
    pub plain: bool,

    /// Print each different result once, with the repositories that gave it
    ///
    /// This is at the end, when all are known. Results are the same if the exit status and all output are. Commands get no input.
    #[arg(long)]
    pub group: bool,

    /// Leave out repositories in which the command succeeded and printed nothing
    ///
    /// Failures are always shown. The last line says how many are left out. Commands get no input, and their output appears once they have ended.
    #[arg(long)]
    pub hide_empty: bool,

    /// Print the results as JSON: the output and exit status for each repository
    ///
    /// Nothing else is printed. Commands get no input.
    #[arg(long)]
    pub json: bool,
}
