use clap::Args;

#[derive(Args, Debug)]
pub struct ListArgs {
    /// Print all details of each repository, on several lines
    #[arg(short, long, conflicts_with = "json")]
    pub long: bool,

    /// Print repository details as JSON
    #[arg(long)]
    pub json: bool,
}
