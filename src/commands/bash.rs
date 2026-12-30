use crate::cli::args::BashArgs;
use crate::contract::{Plan, Search, View};
use crate::placeholder::processor::needed_for;
use crate::placeholder::processor::render_placeholders;
use crate::placeholder::shell::render_shell;
use crate::print::needed_for_info;
use crate::program::command;
use crate::style::command_line;
use clap_complete::Shell;

pub fn bash<'a>(search: Search, view: &View, opts: &'a BashArgs) -> Plan<'a> {
    let args = opts.command.join(" ");
    let search = Search {
        needed: needed_for_info(view) | needed_for(&args),
        ..search
    };

    let bin = "bash";

    Plan::each(search, move |status| {
        let rendered = render_placeholders(&args, &status.without_passwords());
        let shown = command_line(bin, &["-c", &rendered]);
        let (code, env) = render_shell(&args, Shell::Bash, status);
        let mut command = command(bin, ["-c", code.as_str()], &status.repo_path);
        env.export(&mut command);

        (shown, command)
    })
}
