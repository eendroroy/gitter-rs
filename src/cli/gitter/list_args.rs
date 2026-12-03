use clap::Args;

#[derive(Args, Debug)]
pub struct ListArgs {
    /// Print repository details as JSON
    #[arg(long)]
    pub json: bool,
}
