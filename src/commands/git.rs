use crate::cli::GitArgs;
use crate::contract::{HowToRun, Outcome, Search, Stop, View};
use crate::execute::run_per_repo;
use crate::find::find_repos;
use crate::placeholder::processor::needed_for;
use crate::placeholder::render_args::render_template_args;
use crate::print::{needed_for_info, show};
use crate::program::command;
use crate::style::command_line;

pub async fn git(
    search: Search,
    view: &View,
    how: &HowToRun,
    args: &GitArgs,
) -> Result<Outcome, Stop> {
    let args_template = args.args.join(" ");
    let search = Search {
        needed: needed_for_info(view) | needed_for(&args_template),
        ..search
    };
    let repos = find_repos(&search).await?;

    let mut show = show(&search, view, how, &repos);
    run_per_repo(&search, how, &repos, show.as_mut(), |status| {
        let shown = render_template_args(&args.args, &status.without_passwords());
        let shown = command_line("git", &shown);
        let args = render_template_args(&args.args, status);
        let command = command("git", &args, &status.repo_path);

        (shown, command)
    })
}
