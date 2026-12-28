use super::command;
use crate::print_error;
use crate::style::tip;
use clap::ArgMatches;
use clap::parser::ValueSource;
use std::process;

/// These change nothing by mistake, so every command takes them.
const HARMLESS: [&str; 2] = ["directory", "color"];

/// Exits with a message if a common option was given that the command does not use. Ignoring it
/// could do damage: `gitter -f name:api meta remove web` would remove `web`. `command` hides these
/// options from the help. Defaults from environment variables are not meant for one command.
pub fn reject_unused(matches: &ArgMatches) {
    let root = command();
    let (mut command, mut matches) = (&root, matches);
    let mut path = String::new();
    while let Some((name, below)) = matches.subcommand() {
        command = command.find_subcommand(name).expect("a command of gitter");
        matches = below;
        path = format!("{path} {name}");
    }
    let is_common = |id: &str| root.get_arguments().any(|arg| arg.get_id() == id);
    let unused = command.get_arguments().filter(|arg| arg.is_hide_set()).find(|arg| {
        let id = arg.get_id().as_str();
        is_common(id)
            && !HARMLESS.contains(&id)
            && matches.value_source(id) == Some(ValueSource::CommandLine)
    });
    if let Some(option) = unused.and_then(|arg| arg.get_long()) {
        let tip = tip(&format!("see `gitter help{path}`"));
        print_error!("`gitter{path}` does not use --{option}{tip}");
        process::exit(2);
    }
}
