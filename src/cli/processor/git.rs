use crate::cli::gitter::{GitArgs, OutputArgs, RepoArgs};
use crate::cli::processor::helper::{command, find_repos, render_template_args, run_per_repo};
use crate::placeholder::processor::needed_for;
use crate::style::command_line;

pub async fn git(repo: &RepoArgs, cmd: &OutputArgs, args: &GitArgs) {
    let args_template = args.args.join(" ");
    let repos = find_repos(repo, cmd.shows_info(), needed_for(&args_template)).await;

    run_per_repo(repo, cmd, &repos, |status| {
        let args = render_template_args(&args.args, status);
        let shown = command_line("git", &args);
        let command = command("git", &args, &status.repo_path);

        (shown, command)
    });
}
