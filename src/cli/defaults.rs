use super::command::config;
use crate::config::at_odds;
use clap::parser::ValueSource;
use clap::{Arg, ArgMatches, Command};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// These decide which others make sense, so they come first.
const FIRST: [&str; 4] = ["json", "long", "tree", "fetch"];

/// These take `--jobs` and `--timeout` only together with `--fetch`.
const FETCHING: [&str; 3] = ["list", "tidy", "meta status"];

/// The command line with the defaults that the configuration files have for its command, to be parsed
/// again, or `None` if there are none. An option that was given wins over a default, also over one
/// that does not go together with it. Options in `off` were turned off by a saved command.
/// `after_command` is where the options of the command can go. They must come before the first word of
/// a git command, program or snippet, which would get them otherwise.
pub fn with_defaults(
    root: &Command,
    matches: &ArgMatches,
    args: &[OsString],
    after_command: usize,
    off: &[String],
) -> Option<Vec<OsString>> {
    let (mut command, mut matches) = (root, matches);
    let mut names = Vec::new();
    let mut options = given(command, matches);
    while let Some((name, below)) = matches.subcommand() {
        command = command.find_subcommand(name)?;
        matches = below;
        names.push(name);
        options.extend(given(command, matches));
    }
    let path = match names.as_slice() {
        // Without a command, the arguments are for git.
        [] => "git".to_string(),
        ["meta"] => "meta status".to_string(),
        names => names.join(" "),
    };

    // A mistake in the file was reported before.
    let mut defaults = config().ok()?.command_defaults(&path);
    defaults.sort_by_key(|(name, _)| !FIRST.contains(name));
    // As a default, `plain` gives way to these two, as on the command line. One that was given does not.
    let is_plain = options.iter().any(|option| option == "plain");
    let (mut before, mut after) = (Vec::new(), Vec::new());
    for (name, mut argument) in defaults {
        let is_idle = ["jobs", "timeout"].contains(&name)
            && FETCHING.contains(&path.as_str())
            && !options.iter().any(|option| option == "fetch");
        if is_idle
            || (is_plain && ["show-info", "show-command"].contains(&name))
            || off.iter().any(|option| option == name)
            || options.iter().any(|option| option == name || at_odds(&path, option, name))
        {
            continue;
        }
        if name == "file" {
            argument = in_directory(argument, matches);
        }
        options.push(name.to_string());
        let is_own = command.get_arguments().any(|arg| arg.get_long() == Some(name));
        if is_own { &mut after } else { &mut before }.push(argument);
    }
    if before.is_empty() && after.is_empty() {
        return None;
    }
    let (start, end) = args.split_at(after_command);
    let (program, start) = start.split_at(1);
    Some([program, &before, start, &after, end].concat())
}

/// The default `--file` in the directory of `--pwd`, where the metafile is without a default too. One
/// on the command line is relative to the current directory.
fn in_directory(argument: OsString, matches: &ArgMatches) -> OsString {
    let directory = matches.get_one::<PathBuf>("directory").filter(|dir| *dir != Path::new("."));
    match (directory, argument.to_str().and_then(|text| text.strip_prefix("--file="))) {
        (Some(directory), Some(file)) => {
            let mut argument = OsString::from("--file=");
            argument.push(directory.join(file));
            argument
        }
        _ => argument,
    }
}

/// The long names of the options of `command` that are on the command line.
fn given(command: &Command, matches: &ArgMatches) -> Vec<String> {
    let is_given = |arg: &&Arg| {
        let id = arg.get_id().as_str();
        matches.try_contains_id(id).is_ok()
            && matches.value_source(id) == Some(ValueSource::CommandLine)
    };
    let given = command.get_arguments().filter(is_given);
    given.filter_map(Arg::get_long).map(String::from).collect()
}
