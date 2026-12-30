use super::file::find_script;
use crate::cli::command_line::{ScriptArgs, resolve_shell, shell_bin};
use crate::cli::execute::{render_template_args, run_per_repo};
use crate::cli::find::find_repos;
use crate::cli::print::needed_for_info;
use crate::contract::{HowToRun, Outcome, Search, Stop, View};
use crate::placeholder::processor::needed_for;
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

    run_per_repo(&search, view, how, &repos, |status| {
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
