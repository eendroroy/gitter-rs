use super::file::find_script;
use crate::cli::{ScriptArgs, resolve_shell, shell_bin};
use crate::contract::{HowToRun, Outcome, Search, Stop, View};
use crate::execute::run_per_repo;
use crate::find::find_repos;
use crate::placeholder::processor::needed_for;
use crate::placeholder::render_args::render_template_args;
use crate::print::{needed_for_info, show};
use crate::program::command;
use crate::style::command_line;
use std::ffi::OsStr;

pub async fn script_raw(
    search: Search,
    view: &View,
    how: &HowToRun,
    scripting: &ScriptArgs,
) -> Result<Outcome, Stop> {
    let script = find_script(&scripting.path)?;
    let search = Search {
        needed: needed_for_info(view) | needed_for(&scripting.args.join(" ")),
        ..search
    };
    let repos = find_repos(&search).await?;

    let bin = shell_bin(resolve_shell(scripting.shell));

    let mut show = show(&search, view, how, &repos);
    run_per_repo(&search, how, &repos, show.as_mut(), |status| {
        let shown = render_template_args(&scripting.args, &status.without_passwords());
        let shown =
            command_line(bin, &[&[script.to_string_lossy().into_owned()], &shown[..]].concat());
        let args = render_template_args(&scripting.args, status);
        // Windows PowerShell takes what follows for code, and would run the arguments with it.
        let as_file = (bin == "powershell" && !args.is_empty()).then_some(OsStr::new("-File"));
        let args = as_file
            .into_iter()
            .chain([script.as_os_str()])
            .chain(args.iter().map(OsStr::new));
        let command = command(bin, args, &status.repo_path);

        (shown, command)
    })
}
