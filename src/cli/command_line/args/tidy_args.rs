use super::FetchArgs;
use clap::Args;

#[derive(Args, Debug)]
pub struct TidyArgs {
    /// Delete the branches, instead of only showing them
    #[arg(long)]
    pub delete: bool,

    #[command(flatten)]
    pub fetch: FetchArgs,
}
