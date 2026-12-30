use crate::cli::command_line::{ExecArgs, OutputArgs, RepoArgs, argv};
use crate::cli::execute::{render_template_args, run_per_repo, shell_code};
use crate::cli::find::find_repos;
use crate::contract::{Outcome, Selection, Stop};
use crate::placeholder::processor::needed_for;
use crate::placeholder::shell::render_shell_args;
use crate::program::command;
use crate::style::command_line;
use std::ffi::OsString;

/// Program arguments without the `--` that may separate them from the program. With another `--`
/// before the program (`gitter exec -- rm -- -f`), the second one belongs to the program.
fn program_args<'a>(command: &'a [String], argv: &[OsString]) -> &'a [String] {
    let args = &command[1..];
    let escaped = argv
        .len()
        .checked_sub(command.len() + 1)
        .is_some_and(|index| argv[index] == "--");
    match args {
        [first, rest @ ..] if first == "--" && !escaped => rest,
        _ => args,
    }
}

pub async fn exec(
    repo: &RepoArgs,
    selection: &Selection,
    cmd: &OutputArgs,
    opts: &ExecArgs,
) -> Result<Outcome, Stop> {
    let bin = &opts.command[0];
    let program_args = program_args(&opts.command, argv());
    let args_template = program_args.join(" ");
    let repos = find_repos(repo, selection, cmd.shows_info(), needed_for(&args_template)).await?;
    let shell_code = shell_code(bin, program_args);

    run_per_repo(repo, cmd, &repos, |status| {
        let shown = render_template_args(program_args, &status.without_passwords());
        let shown = command_line(bin, &shown);
        let command = match &shell_code {
            Some((shell, code)) => {
                let (args, env) = render_shell_args(program_args, code, *shell, status);
                let mut command = command(bin, &args, &status.repo_path);
                env.export(&mut command);
                command
            }
            None => command(bin, render_template_args(program_args, status), &status.repo_path),
        };

        (shown, command)
    })
}
