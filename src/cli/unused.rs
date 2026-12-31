use super::args::{GitterCommand, HowArgs};
use super::{Gitter, command};
use crate::print_error;
use crate::style::tip;
use clap::ArgMatches;
use clap::parser::ValueSource;
use std::process;

/// These change nothing by mistake, so every command takes them.
const HARMLESS: [&str; 3] = ["directory", "color", "no_defaults"];

/// Returns an error if a common option was given that the command does not use. Ignoring it
/// could do damage: `gitter -f name:api meta remove web` would remove `web`. `command` hides these
/// options from the help. Defaults from a configuration file are not meant for one command.
/// Returns the names of the command.
pub fn reject_unused(matches: &ArgMatches) -> Result<String, Unused> {
    let root = command();
    let (json_before, group_before) = (matches.get_flag("json"), matches.get_flag("group"));
    let (mut command, mut matches) = (&root, matches);
    let mut path = String::new();
    while let Some((name, below)) = matches.subcommand() {
        command = command.find_subcommand(name).expect("a command of gitter");
        matches = below;
        path = format!("{path} {name}");
    }
    let is_common = |id: &str| root.get_arguments().any(|arg| arg.get_id() == id);
    let found = command.get_arguments().filter(|arg| arg.is_hide_set()).find(|arg| {
        let id = arg.get_id().as_str();
        is_common(id)
            && !HARMLESS.contains(&id)
            && matches.value_source(id) == Some(ValueSource::CommandLine)
    });
    if let Some(option) = found.and_then(|arg| arg.get_long()) {
        return Err(unused(&path, option, &format!("see `gitter help{path}`")));
    }
    let given = |id: &str| matches!(matches.try_get_one::<bool>(id), Ok(Some(true)));
    let format = match path.as_str() {
        " list" if given("long") => Some("long"),
        "" | " list" | " git" | " exec" | " script" if json_before || given("json") => Some("json"),
        "" | " git" | " exec" | " script" if group_before || given("group") => Some("group"),
        _ => None,
    };
    if let Some(format) = format {
        // Other formats have no info lines.
        for (id, option) in [
            ("info_template", "info-template"),
            ("align", "align"),
            ("show_info", "show-info"),
            ("show_command", "show-command"),
        ] {
            // `--group` has other lines with columns.
            let is_used = format == "group" && option == "align";
            if !is_used && matches.value_source(id) == Some(ValueSource::CommandLine) {
                let advice = "it is for the lines about each repository, which are not shown";
                return Err(unused(&format!("{path} --{format}"), option, advice));
            }
        }
    }
    Ok(path)
}

/// Brings together the options for how to run that come before the command and those after it, in
/// `cli.how` or in the command of `meta`. Returns an error if the command does not use one:
/// without `--dry-run`, it would run for real.
pub fn merge_how(cli: &mut Gitter, path: &str) -> Result<(), Unused> {
    let how = &mut cli.how;
    let own = match &mut cli.command {
        None => return Ok(()),
        Some(GitterCommand::Git(args)) => args.how,
        Some(GitterCommand::Exec(args)) => args.how,
        Some(GitterCommand::Script(args)) => args.how,
        Some(GitterCommand::Run(args)) => args.how,
        Some(GitterCommand::List(args)) if how.json => {
            let other = [(args.long, "long"), (args.tree, "tree")];
            if let Some((_, other)) = other.into_iter().find(|(given, _)| *given) {
                let advice = "they are different formats";
                return Err(unused(&format!("{path} --{other}"), "json", advice));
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
                        return Err(unused(path, option, &format!("see `gitter help{path}`")));
                    }
                }
                GitterCommand::Man(args) => {
                    if args.former_directory.is_some() {
                        return Err(Unused {
                            problem: "`gitter man` writes pages only with --write".to_string(),
                            advice: "use `gitter man --write <DIRECTORY>`".to_string(),
                        });
                    }
                    if args.write.is_some() {
                        args.dry_run |= std::mem::take(&mut how.dry_run);
                    } else if how.dry_run {
                        return Err(unused(path, "dry-run", "it is for --write"));
                    }
                }
                _ => {}
            }
            let options = [
                (how.dry_run, "dry-run", "it only shows something, and changes nothing"),
                (how.jobs.is_some(), "jobs", "it is for git, exec, script, meta sync and --fetch"),
                (how.fail_fast, "fail-fast", RUNS),
                (how.ok_status.is_some(), "ok-status", RUNS),
                (how.timeout.is_some(), "timeout", "it is for git, exec, script and --fetch"),
                (how.plain, "plain", RUNS),
                (how.group, "group", RUNS),
                (how.hide_empty, "hide-empty", RUNS),
                (how.json, "json", "it is for commands that list or run something"),
            ];
            if let Some((_, option, advice)) = options.into_iter().find(|(given, ..)| *given) {
                return Err(unused(path, option, advice));
            }
            return Ok(());
        }
    };
    how.dry_run |= own.dry_run;
    how.jobs = own.jobs.or(how.jobs);
    how.fail_fast |= own.fail_fast;
    how.ok_status = own.ok_status.or(how.ok_status);
    how.timeout = own.timeout.or(how.timeout);
    how.plain |= own.plain;
    how.json |= own.json;
    how.group |= own.group;
    how.hide_empty |= own.hide_empty;
    let formats = [(how.plain, "plain"), (how.json, "json")];
    let Some((_, format)) = formats.into_iter().find(|(given, _)| *given) else {
        return Ok(());
    };
    let (one, advice) = match how {
        HowArgs { group: true, .. } => ("group", "they print the results in different ways"),
        HowArgs { hide_empty: true, .. } => {
            ("hide-empty", "it is for output with a line about each repository")
        }
        _ => return Ok(()),
    };
    Err(unused(&format!("{path} --{one}"), format, advice))
}

const RUNS: &str = "it is for git, exec and script";

/// An option that the command does not use.
pub struct Unused {
    pub problem: String,
    advice: String,
}

impl Unused {
    pub fn exit(self) -> ! {
        print_error!("{}{}", self.problem, tip(&self.advice));
        process::exit(2);
    }
}

fn unused(path: &str, option: &str, advice: &str) -> Unused {
    Unused {
        problem: format!("`gitter{path}` does not use --{option}"),
        advice: advice.to_string(),
    }
}
