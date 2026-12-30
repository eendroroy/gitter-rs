//! The way of a command through the program, from the arguments to the outcome.

use crate::cli::receive;
use crate::commands::plan;
use crate::contract::{Checked, Found, Outcome, Plan, Run, Stop};
use crate::execute::{outcome, run_per_repo};
use crate::failed;
use crate::find::find_repos;
use crate::print::{show, warn_all_undecided};
use crate::print_warn;
use crate::validate::validate;
use std::ffi::OsString;

/// Exits by itself only if clap or the configuration files refuse the arguments.
pub async fn run(args: impl IntoIterator<Item = OsString>) -> Result<Outcome, Stop> {
    let Checked {
        command,
        search,
        view,
        how,
        escaped,
    } = validate(receive(args))?;
    match plan(&command, search, &view, how.dry_run, escaped)? {
        Plan::Direct(work) => work.await,
        Plan::Search(search, then) => then(find_repos(search).await?),
        Plan::Each(search, build) => {
            let found = find_repos(search).await?;
            warn_all_undecided(&found.repos);
            let mut show = show(&found.search, &view, &how, &found.repos);
            let runs = run_per_repo(&how, &found.repos, show.as_mut(), build);
            // Before the end is printed, as nobody may read it: `| head` then ends the program.
            if !how.dry_run {
                remember(&found, &runs);
            }
            show.end(&runs);
            Ok(outcome(&found.repos, &runs))
        }
    }
}

/// Remembers for `--failed` where a command did not succeed, also where it was skipped or could not
/// run, as the repository is `unreadable`.
fn remember(Found { search, base, repos }: &Found, runs: &[Run]) {
    let results = repos.props.iter().zip(runs);
    let results = results.map(|(props, run)| (props.repo_path.clone(), run.succeeded()));
    let unreadable =
        repos.unreadable.iter().map(|failure| (failure.props.repo_path.clone(), false));
    if let Err(problem) = failed::save(base, search.failed, results.chain(unreadable)) {
        print_warn!("{problem}");
    }
}
