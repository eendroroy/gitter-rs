use crate::cli::gitter::{ExecArgs, OutputArgs, RepoArgs};
use crate::cli::processor::helper::{command, find_repos, render_template_args, run_per_repo};
use crate::placeholder::processor::needed_for;
use colored::Colorize;

pub async fn exec(repo: &RepoArgs, cmd: &OutputArgs, opts: &ExecArgs) {
    let bin = opts.program.clone();
    let args_template = opts.args.join(" ");
    let repos = find_repos(repo, needed_for(&args_template)).await;

    run_per_repo(repo, cmd, &repos, |status| {
        let args = render_template_args(&opts.args, status);
        let command_line = format!("{} {}", bin.green(), args.join(" ").yellow());
        let command = command(&bin, &args, &status.repo_path);

        (command_line, command)
    });
}
