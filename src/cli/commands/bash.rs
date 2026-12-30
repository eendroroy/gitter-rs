use crate::cli::command_line::{BashArgs, OutputArgs, RepoArgs};
use crate::cli::execute::run_per_repo;
use crate::cli::find::find_repos;
use crate::contract::{Outcome, Selection, Stop};
use crate::placeholder::processor::needed_for;
use crate::placeholder::processor::render_placeholders;
use crate::placeholder::shell::render_shell;
use crate::program::command;
use crate::style::command_line;
use clap_complete::Shell;

pub async fn bash(
    repo: &RepoArgs,
    selection: &Selection,
    cmd: &OutputArgs,
    opts: &BashArgs,
) -> Result<Outcome, Stop> {
    let args = opts.command.join(" ");
    let repos = find_repos(repo, selection, cmd.shows_info(), needed_for(&args)).await?;

    let bin = "bash";

    run_per_repo(repo, cmd, &repos, |status| {
        let rendered = render_placeholders(&args, &status.without_passwords());
        let shown = command_line(bin, &["-c", &rendered]);
        let (code, env) = render_shell(&args, Shell::Bash, status);
        let mut command = command(bin, ["-c", code.as_str()], &status.repo_path);
        env.export(&mut command);

        (shown, command)
    })
}
