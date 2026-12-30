use super::FetchArgs;
use clap::Args;

#[derive(Args, Debug)]
pub struct ListArgs {
    /// Print all details of each repository, on several lines
    #[arg(short, long, conflicts_with = "json")]
    pub long: bool,

    /// Print the repositories as a tree of directories
    #[arg(long, conflicts_with_all = ["long", "json"])]
    pub tree: bool,

    /// Print repository details as JSON
    #[arg(long)]
    pub json: bool,

    #[command(flatten)]
    pub fetch: FetchArgs,
}
