use super::FetchArgs;
use clap::Args;

#[derive(Args, Debug)]
pub struct TidyArgs {
    /// Delete the branches, instead of only showing them
    #[arg(long)]
    pub delete: bool,

    /// Also select branches that look squash-merged
    ///
    /// Their upstream was deleted, and merging them would change nothing in the default branch of the
    /// remote. That is no proof: somebody can have made the same change. With --delete, they are
    /// deleted too.
    #[arg(long)]
    pub squashed: bool,

    #[command(flatten)]
    pub fetch: FetchArgs,
}
