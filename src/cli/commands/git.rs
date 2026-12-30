use crate::cli::command_line::{GitArgs, OutputArgs, RepoArgs};
use crate::cli::execute::{render_template_args, run_per_repo};
use crate::cli::find::find_repos;
use crate::contract::{Outcome, Selection, Stop};
use crate::placeholder::processor::needed_for;
use crate::program::command;
use crate::style::command_line;

pub async fn git(
    repo: &RepoArgs,
    selection: &Selection,
    cmd: &OutputArgs,
    args: &GitArgs,
) -> Result<Outcome, Stop> {
    let args_template = args.args.join(" ");
    let repos = find_repos(repo, selection, cmd.shows_info(), needed_for(&args_template)).await?;

    run_per_repo(repo, cmd, &repos, |status| {
        let shown = render_template_args(&args.args, &status.without_passwords());
        let shown = command_line("git", &shown);
        let args = render_template_args(&args.args, status);
        let command = command("git", &args, &status.repo_path);

        (shown, command)
    })
}
