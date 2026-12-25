use crate::cli::gitter::{ExecArgs, OutputArgs, RepoArgs};
use crate::cli::processor::helper::{
    command, find_repos, render_template_args, run_per_repo, shell_code,
};
use crate::placeholder::processor::needed_for;
use crate::placeholder::shell::render_shell_args;
use colored::Colorize;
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

pub async fn exec(repo: &RepoArgs, cmd: &OutputArgs, opts: &ExecArgs) {
    let bin = &opts.command[0];
    let argv: Vec<OsString> = std::env::args_os().collect();
    let program_args = program_args(&opts.command, &argv);
    let args_template = program_args.join(" ");
    let repos = find_repos(repo, needed_for(&args_template)).await;
    let shell_code = shell_code(bin, program_args);

    run_per_repo(repo, cmd, &repos, |status| {
        let args = render_template_args(program_args, status);
        let command_line = format!("{} {}", bin.green(), args.join(" ").yellow());
        let command = match &shell_code {
            Some((shell, code)) => {
                let (args, env) = render_shell_args(program_args, code, *shell, status);
                let mut command = command(bin, &args, &status.repo_path);
                env.export(&mut command);
                command
            }
            None => command(bin, &args, &status.repo_path),
        };

        (command_line, command)
    });
}
