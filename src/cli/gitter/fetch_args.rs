use super::HowArgs;
use crate::program::Limit;
use clap::Args;

#[derive(Args, Debug, Clone, Copy, Default)]
pub struct FetchArgs {
    /// Run `git fetch` in the repositories first, to compare with what the remotes have now
    ///
    /// Only in those that `--filter` selects, unless fetching can change that, as with `behind:`.
    /// 8 at once, or as many as --jobs before the command says. --timeout works too.
    #[arg(long)]
    pub fetch: bool,

    /// Set from the `--jobs` option before the command
    #[arg(skip)]
    pub jobs: Option<u16>,

    /// Set from the `--timeout` option before the command
    #[arg(skip)]
    pub timeout: Option<Limit>,
}

impl FetchArgs {
    /// Takes the options for how to run from `how`, if there is something to run.
    pub fn merge(&mut self, how: &mut HowArgs) {
        if self.fetch {
            self.jobs = how.jobs.take();
            self.timeout = how.timeout.take();
        }
    }
}
