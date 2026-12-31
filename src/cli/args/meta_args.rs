use super::{FetchArgs, HowArgs};
use clap::{Args, Subcommand, ValueHint};
use std::path::PathBuf;

#[derive(Args, Debug)]
pub struct MetaArgs {
    /// Metafile to use (default: `.gitter.meta.toml` in the working directory)
    #[arg(long, global = true, value_name = "FILE", value_hint = ValueHint::FilePath)]
    pub file: Option<PathBuf>,

    /// Show what a command would change, without changing it
    #[arg(short = 'n', long)]
    pub dry_run: bool,

    /// Print the status as JSON
    #[arg(long)]
    pub json: bool,

    #[command(flatten)]
    pub fetch: FetchArgs,

    /// Without a subcommand, shows the status
    #[command(subcommand)]
    pub command: Option<MetaCommand>,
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
    /// Give repositories of the metafile a label, for the filter `label:`
    Label(MetaLabelArgs),
    /// Take a label away from repositories of the metafile
    Unlabel(MetaLabelArgs),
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

impl MetaArgs {
    /// Gives the options that come before the subcommand to it, and takes those from `how` that it
    /// has too. If it does not have one of its own that was given, returns the name of that.
    pub fn merge(&mut self, how: &mut HowArgs) -> Result<(), &'static str> {
        self.json |= std::mem::take(&mut how.json);
        how.dry_run |= self.dry_run;
        if let Some(dry_run) = self.dry_run_mut() {
            *dry_run |= std::mem::take(&mut how.dry_run);
        }
        if let Some(MetaCommand::Sync(args)) = &mut self.command {
            args.jobs = args.jobs.or(how.jobs.take());
        }
        match &mut self.command {
            Some(MetaCommand::Status(args)) => {
                args.json |= self.json;
                args.fetch.fetch |= self.fetch.fetch;
                args.fetch.merge(how);
            }
            Some(_) if self.fetch.fetch => return Err("fetch"),
            Some(MetaCommand::List(args)) => args.json |= self.json,
            Some(_) if self.json => return Err("json"),
            Some(_) => {}
            None => self.fetch.merge(how),
        }
        Ok(())
    }

    /// The `--dry-run` flag of the subcommand, if that changes anything.
    fn dry_run_mut(&mut self) -> Option<&mut bool> {
        match self.command.as_mut()? {
            MetaCommand::Init(args) => Some(&mut args.dry_run),
            MetaCommand::Add(args) => Some(&mut args.dry_run),
            MetaCommand::Remove(args) => Some(&mut args.dry_run),
            MetaCommand::Label(args) | MetaCommand::Unlabel(args) => Some(&mut args.dry_run),
            MetaCommand::Dump(args) => Some(&mut args.dry_run),
            MetaCommand::Sync(args) => Some(&mut args.dry_run),
            MetaCommand::Status(_) | MetaCommand::List(_) => None,
        }
    }
}

#[derive(Args, Debug)]
pub struct MetaInitArgs {
    /// Overwrite an existing metafile
    #[arg(long)]
    pub force: bool,

    /// Show what would change, without changing it
    #[arg(short = 'n', long)]
    pub dry_run: bool,
}

#[derive(Args, Debug)]
pub struct MetaAddArgs {
    /// Remote URL of the repository, or `-` to read many from standard input
    ///
    /// The list has one URL on each line. The directory of the repository can follow after a space;
    /// without it, it gets the name in the URL. If a line is wrong, nothing is recorded.
    #[arg(value_hint = ValueHint::Url)]
    pub url: String,

    /// Parent directory of the repository, relative to the workspace
    #[arg(short, long, default_value = ".", value_hint = ValueHint::DirPath)]
    pub path: PathBuf,

    /// Repository directory name (defaults to the name in the URL)
    #[arg(short = 'N', long, value_hint = ValueHint::Other)]
    pub name: Option<String>,

    /// Branch to check out
    #[arg(short, long, value_hint = ValueHint::Other)]
    pub branch: Option<String>,

    /// Label for the filter `label:`, or several, separated by commas
    #[arg(long = "label", value_name = "LABEL", value_delimiter = ',', value_hint = ValueHint::Other)]
    pub labels: Vec<String>,

    /// Clone the repository right away
    #[arg(long)]
    pub clone: bool,

    /// Show what would change, without changing it
    #[arg(short = 'n', long)]
    pub dry_run: bool,
}

impl MetaAddArgs {
    /// Whether the addresses come from standard input.
    pub fn reads_list(&self) -> bool {
        self.url == "-"
    }
}

#[derive(Args, Debug)]
pub struct MetaRemoveArgs {
    /// Repository paths or names to remove
    #[arg(required = true, value_name = "REPO", value_hint = ValueHint::Other)]
    pub repos: Vec<String>,

    /// Show what would change, without changing it
    #[arg(short = 'n', long)]
    pub dry_run: bool,
}

#[derive(Args, Debug)]
pub struct MetaLabelArgs {
    // One text, as clap allows no list before another one.
    /// The label, or several, separated by commas: letters, digits and any of `-_./`
    #[arg(value_hint = ValueHint::Other)]
    pub labels: String,

    /// Repository paths or names; without any, those that match --filter
    #[arg(value_name = "REPO", value_hint = ValueHint::Other)]
    pub repos: Vec<String>,

    /// Show what would change, without changing it
    #[arg(short = 'n', long)]
    pub dry_run: bool,
}

#[derive(Args, Debug)]
pub struct MetaDumpArgs {
    /// Drop every entry that is not found, instead of keeping it
    #[arg(long)]
    pub replace: bool,

    /// Drop entries whose directory no longer exists
    #[arg(long, conflicts_with = "replace")]
    pub prune: bool,

    /// The default; still accepted from when it was not
    #[arg(long, hide = true, conflicts_with = "replace")]
    pub merge: bool,

    /// Show what would change, without changing it
    #[arg(short = 'n', long)]
    pub dry_run: bool,
}

#[derive(Args, Debug)]
pub struct MetaSyncArgs {
    /// Skip checking out branches after cloning
    #[arg(long)]
    pub no_checkout: bool,

    /// Leave out the contents of old files, and get them when they are needed
    ///
    /// The history stays complete. This and --depth win over `clone` in the metafile.
    #[arg(long)]
    pub filter_blobs: bool,

    /// Get only the last N commits of each branch
    ///
    /// Commands such as `git log` then know nothing older.
    #[arg(long, value_name = "N", value_hint = ValueHint::Other, value_parser = clap::value_parser!(u32).range(1..=i32::MAX as i64))]
    pub depth: Option<u32>,

    /// Give repositories that are cloned already the recorded address
    ///
    /// For example after a server got another name. Look at --dry-run first: Git then fetches from
    /// the new address, and pushes to it. A name or password in the old one is not kept.
    #[arg(long)]
    pub update_urls: bool,

    /// Number of repositories to clone at once [default: 4]
    #[arg(short, long, value_name = "N", value_hint = ValueHint::Other, value_parser = clap::value_parser!(u16).range(1..))]
    pub jobs: Option<u16>,

    /// Show what would change, without changing it
    #[arg(short = 'n', long)]
    pub dry_run: bool,
}

#[derive(Args, Debug, Default)]
pub struct MetaStatusArgs {
    /// Print the comparison as JSON
    #[arg(long)]
    pub json: bool,

    #[command(flatten)]
    pub fetch: FetchArgs,
}

#[derive(Args, Debug)]
pub struct MetaListArgs {
    /// Print the recorded repositories as JSON
    #[arg(long)]
    pub json: bool,
}
