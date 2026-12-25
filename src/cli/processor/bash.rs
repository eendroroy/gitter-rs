use crate::cli::gitter::{BashArgs, OutputArgs, RepoArgs};
use crate::cli::processor::helper::{command, find_repos, run_per_repo};
use crate::placeholder::processor::needed_for;
use crate::placeholder::processor::render_placeholders;
use crate::placeholder::shell::render_shell;
use clap_complete::Shell;
use colored::Colorize;

pub async fn bash(repo: &RepoArgs, cmd: &OutputArgs, opts: &BashArgs) {
    let args = opts.command.join(" ");
    let repos = find_repos(repo, needed_for(&args)).await;

    let bin = "bash";

    run_per_repo(repo, cmd, &repos, |status| {
        let rendered = render_placeholders(&args, status);
        let command_line = format!("{} -c {}", bin.green(), rendered.yellow());
        let (code, env) = render_shell(&args, Shell::Bash, status);
        let mut command = command(bin, ["-c", code.as_str()], &status.repo_path);
        env.export(&mut command);

        (command_line, command)
    });
}
