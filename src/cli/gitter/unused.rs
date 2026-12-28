use super::{Gitter, GitterCommand, command};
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
/// Returns the names of the command.
pub fn reject_unused(matches: &ArgMatches) -> String {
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
        stop(&path, option, &format!("see `gitter help{path}`"));
    }
    if path == " list"
        && let Some(format) = ["json", "long"].into_iter().find(|id| matches.get_flag(id))
    {
        // Only `list` in its usual form and as a tree has info lines. Not done with
        // `conflicts_with`, for which a default from a variable would count too.
        for (id, option) in [("info_template", "info-template"), ("align", "align")] {
            if matches.value_source(id) == Some(ValueSource::CommandLine) {
                let advice = "it is for the line about each repository, which is not shown";
                stop(&format!("{path} --{format}"), option, advice);
            }
        }
    }
    path
}

/// Brings together the options for how to run that come before the command and those after it, in
/// `cli.how` or in the command of `meta`. Exits with a message if the command does not use one:
/// without `--dry-run`, it would run for real.
pub fn merge_how(cli: &mut Gitter, path: &str) {
    let how = &mut cli.how;
    let own = match &mut cli.command {
        None => return,
        Some(GitterCommand::Git(args)) => args.how,
        Some(GitterCommand::Exec(args)) => args.how,
        Some(GitterCommand::Bash(args)) => args.how,
        Some(GitterCommand::Script(args)) => args.how,
        Some(command) => {
            if let GitterCommand::Meta(args) = command
                && !args.merge(how)
            {
                stop(path, "json", &format!("see `gitter help{path}`"));
            }
            let unused = [
                (how.dry_run, "dry-run", "it only shows something, and changes nothing"),
                (how.jobs.is_some(), "jobs", "it is for git, exec, bash, script and meta sync"),
                (how.fail_fast, "fail-fast", RUNS),
                (how.plain, "plain", RUNS),
            ];
            if let Some((_, option, advice)) = unused.into_iter().find(|(given, ..)| *given) {
                stop(path, option, advice);
            }
            return;
        }
    };
    how.dry_run |= own.dry_run;
    how.jobs = own.jobs.or(how.jobs);
    how.fail_fast |= own.fail_fast;
    how.plain |= own.plain;
}

const RUNS: &str = "it is for git, exec, bash and script";

fn stop(path: &str, option: &str, advice: &str) -> ! {
    print_error!("`gitter{path}` does not use --{option}{}", tip(advice));
    process::exit(2);
}
