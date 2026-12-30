use super::file::find_script;
use crate::cli::args::{ScriptArgs, resolve_shell, shell_bin};
use crate::contract::{Plan, Search, Stop, View};
use crate::placeholder::processor::needed_for;
use crate::placeholder::render_args::render_template_args;
use crate::print::needed_for_info;
use crate::program::command;
use crate::style::command_line;
use std::ffi::OsStr;

pub fn script_raw<'a>(
    search: Search,
    view: &View,
    scripting: &'a ScriptArgs,
) -> Result<Plan<'a>, Stop> {
    let script = find_script(&scripting.path)?;
    let search = Search {
        needed: needed_for_info(view) | needed_for(&scripting.args.join(" ")),
        ..search
    };

    let bin = shell_bin(resolve_shell(scripting.shell));

    Ok(Plan::each(search, move |status| {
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
    }))
}
