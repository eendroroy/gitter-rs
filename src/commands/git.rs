use crate::cli::args::GitArgs;
use crate::contract::{Plan, Search, View};
use crate::placeholder::processor::needed_for;
use crate::placeholder::render_args::render_template_args;
use crate::print::needed_for_info;
use crate::program::command;
use crate::style::command_line;

pub fn git<'a>(search: Search, view: &View, args: &'a GitArgs) -> Plan<'a> {
    let args_template = args.args.join(" ");
    let search = Search {
        needed: needed_for_info(view) | needed_for(&args_template),
        ..search
    };

    Plan::each(search, move |status| {
        let shown = render_template_args(&args.args, &status.without_passwords());
        let shown = command_line("git", &shown);
        let args = render_template_args(&args.args, status);
        let command = command("git", &args, &status.repo_path);

        (shown, command)
    })
}
