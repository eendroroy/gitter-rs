use crate::placeholder::processor::needed_for;
use crate::cli::gitter::{GitArgs, OutputArgs, RepoArgs};
use crate::cli::processor::helper::{command, find_repos, render_template_args, run_per_repo};
use colored::Colorize;

pub async fn git(repo: &RepoArgs, cmd: &OutputArgs, args: &GitArgs) {
    let args_template = args.args.join(" ");
    let repos = find_repos(repo, needed_for(&args_template)).await;

    run_per_repo(repo, cmd, &repos, |status| {
        let args = render_template_args(&args.args, status);
        let command_line = format!("{} {}", "git".green(), args.join(" ").yellow());
        let command = command("git", &args, &status.repo_path);

        (command_line, command)
    });
}
