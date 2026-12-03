use clap::{Args, Subcommand, ValueHint};
use std::path::PathBuf;

#[derive(Args, Debug)]
pub struct MetaArgs {
    /// Metafile to use for all meta subcommands unless overridden by a subcommand `--file`
    #[command(flatten)]
    pub file: MetaFileArg,

    #[command(subcommand)]
    pub command: MetaCommand,
}

#[derive(Subcommand, Debug)]
pub enum MetaCommand {
    /// Create an empty metafile
    Init(MetaInitArgs),
    /// Record a repository in the metafile
    Add(MetaAddArgs),
    /// Remove repositories from the metafile (never deletes them from disk)
    #[command(visible_alias = "rm")]
    Remove(MetaRemoveArgs),
    /// Record the repositories found in the workspace
    #[command(alias = "save")]
    Dump(MetaDumpArgs),
    /// Clone the repositories recorded in the metafile
    #[command(alias = "restore")]
    Sync(MetaSyncArgs),
    /// Compare the metafile with the repositories on disk
    Status(MetaStatusArgs),
    /// List the repositories recorded in the metafile
    #[command(visible_alias = "ls")]
    List(MetaListArgs),
}

#[derive(Args, Debug, Clone)]
pub struct MetaFileArg {
    /// Metafile to use (default: `.gitter.meta.toml` in the working directory)
    #[arg(long, value_name = "FILE", value_hint = ValueHint::FilePath)]
    pub file: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub struct MetaInitArgs {
    #[command(flatten)]
    pub file: MetaFileArg,

    /// Overwrite an existing metafile
    #[arg(long)]
    pub force: bool,

    /// Display actions without performing them
    #[arg(short = 'n', long)]
    pub dry_run: bool,
}

#[derive(Args, Debug)]
pub struct MetaAddArgs {
    #[command(flatten)]
    pub file: MetaFileArg,

    /// Repository remote url
    #[arg(value_hint = ValueHint::Url)]
    pub url: String,

    /// Parent directory of the repository, relative to the workspace
    #[arg(short, long, default_value = ".", value_hint = ValueHint::DirPath)]
    pub path: PathBuf,

    /// Repository directory name (defaults to the name in the url)
    #[arg(short = 'N', long)]
    pub name: Option<String>,

    /// Branch to check out
    #[arg(short, long)]
    pub branch: Option<String>,

    /// Clone the repository right away
    #[arg(long)]
    pub clone: bool,

    /// Display actions without performing them
    #[arg(short = 'n', long)]
    pub dry_run: bool,
}

#[derive(Args, Debug)]
pub struct MetaRemoveArgs {
    #[command(flatten)]
    pub file: MetaFileArg,

    /// Repository paths or names to remove
    #[arg(required = true, value_name = "REPO")]
    pub repos: Vec<String>,

    /// Display actions without performing them
    #[arg(short = 'n', long)]
    pub dry_run: bool,
}

#[derive(Args, Debug)]
pub struct MetaDumpArgs {
    #[command(flatten)]
    pub file: MetaFileArg,

    /// Keep existing entries and update the ones found, instead of replacing the file
    #[arg(long)]
    pub merge: bool,

    /// With --merge, also drop entries whose directory no longer exists
    #[arg(long, requires = "merge")]
    pub prune: bool,

    /// Display actions without performing them
    #[arg(short = 'n', long)]
    pub dry_run: bool,
}

#[derive(Args, Debug)]
pub struct MetaSyncArgs {
    #[command(flatten)]
    pub file: MetaFileArg,

    /// Skip checking out branches after cloning
    #[arg(long)]
    pub no_checkout: bool,

    /// Number of repositories to clone in parallel
    #[arg(short, long, default_value = "4", value_parser = clap::value_parser!(u16).range(1..))]
    pub jobs: u16,

    /// Display actions without performing them
    #[arg(short = 'n', long)]
    pub dry_run: bool,
}

#[derive(Args, Debug)]
pub struct MetaStatusArgs {
    #[command(flatten)]
    pub file: MetaFileArg,

    /// Print the comparison as JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug)]
pub struct MetaListArgs {
    #[command(flatten)]
    pub file: MetaFileArg,
}
