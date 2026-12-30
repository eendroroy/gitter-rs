//! `gitter exec`: runs any program.

mod shell_code;

use crate::cli::ExecArgs;
use crate::contract::{HowToRun, Outcome, Search, Stop, View};
use crate::execute::run_per_repo;
use crate::find::find_repos;
use crate::placeholder::processor::needed_for;
use crate::placeholder::render_args::render_template_args;
use crate::placeholder::shell::render_shell_args;
use crate::print::{needed_for_info, show};
use crate::program::command;
use crate::style::command_line;
use shell_code::shell_code;

/// Program arguments without the `--` that may separate them from the program. If the program was
/// `escaped` by another one before it (`gitter exec -- rm -- -f`), the second one belongs to it.
fn program_args(command: &[String], escaped: bool) -> &[String] {
    match &command[1..] {
        [first, rest @ ..] if first == "--" && !escaped => rest,
        args => args,
    }
}

pub async fn exec(
    search: Search,
    view: &View,
    how: &HowToRun,
    opts: &ExecArgs,
    escaped: bool,
) -> Result<Outcome, Stop> {
    let bin = &opts.command[0];
    let program_args = program_args(&opts.command, escaped);
    let args_template = program_args.join(" ");
    let search = Search {
        needed: needed_for_info(view) | needed_for(&args_template),
        ..search
    };
    let repos = find_repos(&search).await?;
    let shell_code = shell_code(bin, program_args);

    let mut show = show(&search, view, how, &repos);
    run_per_repo(&search, how, &repos, show.as_mut(), |status| {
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
