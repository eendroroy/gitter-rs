use crate::cli::BashArgs;
use crate::contract::{HowToRun, Outcome, Search, Stop, View};
use crate::execute::run_per_repo;
use crate::find::find_repos;
use crate::placeholder::processor::needed_for;
use crate::placeholder::processor::render_placeholders;
use crate::placeholder::shell::render_shell;
use crate::print::{needed_for_info, show};
use crate::program::command;
use crate::style::command_line;
use clap_complete::Shell;

pub async fn bash(
    search: Search,
    view: &View,
    how: &HowToRun,
    opts: &BashArgs,
) -> Result<Outcome, Stop> {
    let args = opts.command.join(" ");
    let search = Search {
        needed: needed_for_info(view) | needed_for(&args),
        ..search
    };
    let repos = find_repos(&search).await?;

    let bin = "bash";

    let mut show = show(&search, view, how, &repos);
    run_per_repo(&search, how, &repos, show.as_mut(), |status| {
        let rendered = render_placeholders(&args, &status.without_passwords());
        let shown = command_line(bin, &["-c", &rendered]);
        let (code, env) = render_shell(&args, Shell::Bash, status);
        let mut command = command(bin, ["-c", code.as_str()], &status.repo_path);
        env.export(&mut command);

        (shown, command)
    })
}
