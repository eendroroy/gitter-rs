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
    let json_before = matches.get_flag("json");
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
    let given = |id: &str| matches!(matches.try_get_one::<bool>(id), Ok(Some(true)));
    let format = match path.as_str() {
        " list" if given("long") => Some("long"),
        "" | " list" | " git" | " exec" | " bash" | " script" if json_before || given("json") => {
            Some("json")
        }
        _ => None,
    };
    if let Some(format) = format {
        // Other formats have no info lines. Not done with `conflicts_with`, for which a default
        // from a variable would count too.
        for (id, option) in [
            ("info_template", "info-template"),
            ("align", "align"),
            ("show_info", "show-info"),
            ("show_command", "show-command"),
        ] {
            if matches.value_source(id) == Some(ValueSource::CommandLine) {
                let advice = "it is for the lines about each repository, which are not shown";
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
        Some(GitterCommand::Run(args)) => args.how,
        Some(GitterCommand::List(args)) if how.json => {
            let other = [(args.long, "long"), (args.tree, "tree")];
            if let Some((_, other)) = other.into_iter().find(|(given, _)| *given) {
                stop(&format!("{path} --{other}"), "json", "they are different formats");
            }
            args.json = true;
            how.json = false;
            return merge_how(cli, path);
        }
        Some(command) => {
            match command {
                GitterCommand::List(args) => args.fetch.merge(how),
                GitterCommand::Tidy(args) => {
                    args.fetch.merge(how);
                    args.delete &= !std::mem::take(&mut how.dry_run);
                }
                GitterCommand::Meta(args) => {
                    if let Err(option) = args.merge(how) {
                        stop(path, option, &format!("see `gitter help{path}`"));
                    }
                }
                _ => {}
            }
            let unused = [
                (how.dry_run, "dry-run", "it only shows something, and changes nothing"),
                (
                    how.jobs.is_some(),
                    "jobs",
                    "it is for git, exec, bash, script, meta sync and --fetch",
                ),
                (how.fail_fast, "fail-fast", RUNS),
                (how.timeout.is_some(), "timeout", "it is for git, exec, bash, script and --fetch"),
                (how.plain, "plain", RUNS),
                (how.json, "json", "it is for commands that list or run something"),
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
    how.timeout = own.timeout.or(how.timeout);
    how.plain |= own.plain;
    how.json |= own.json;
}

const RUNS: &str = "it is for git, exec, bash and script";

fn stop(path: &str, option: &str, advice: &str) -> ! {
    print_error!("`gitter{path}` does not use --{option}{}", tip(advice));
    process::exit(2);
}
