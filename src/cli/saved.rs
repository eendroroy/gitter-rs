use super::command::{command_without_config, config};
use super::compat::alias;
use super::mistyped::similar;
use crate::config::{self, Saved, as_argument};
use crate::print_error;
use crate::style::{gitter_line, show_controls, tip};
use clap::parser::ValueSource;
use clap::{Arg, ArgMatches, Command};
use std::ffi::OsString;

/// Commands that make no sense to save. `run` could also run itself.
const NOT_SAVED: [&str; 4] = ["run", "completion", "man", "help"];

/// For `gitter run <NAME>`: the command line that it stands for, to be parsed like any other.
/// Options that were given win over saved ones, but both filters apply. Also returns the flags that
/// it turns off, which wins over a default.
pub fn saved_command_line(matches: &ArgMatches) -> Option<(Vec<OsString>, Vec<String>)> {
    let (command, run) = matches.subcommand()?;
    if command != "run" {
        return None;
    }
    let root = command_without_config();
    let given: Vec<(&str, OsString)> = root
        .get_arguments()
        .filter_map(|arg| Some((arg.get_long()?, given(arg, [run, matches])?)))
        .collect();
    let Some(name) = run.get_one::<String>("name") else {
        let action = ["init", "check"].into_iter().find(|name| run.get_flag(name));
        let used = match action {
            Some("init") => &["color", "no-defaults", "dry-run"][..],
            Some(_) => &["color", "no-defaults"],
            None => &["color", "no-defaults", "pwd"],
        };
        let unused = given.iter().find(|(long, _)| !used.contains(long));
        match (unused, action) {
            (Some((option, _)), Some(action)) => fail(
                &format!("`gitter run --{action}` does not use --{option}"),
                "see `gitter help run`",
            ),
            (Some((option, _)), None) => fail(
                &format!("`gitter run` needs a name with --{option}"),
                "it lists them without one",
            ),
            (None, _) => {}
        }
        return None;
    };
    let saved = find(name);
    let more = run.get_many("args").into_iter().flatten().cloned().collect();
    let args = expand(saved, given, more).unwrap_or_else(|problem| {
        let other = saved.global.as_ref().map(|file| format!(" and {}", file.display()));
        let files = format!("{}{}", saved.file.display(), other.unwrap_or_default());
        fail(&format!("saved command `{name}`: {problem}"), &format!("see {files}"))
    });
    if saved.global.is_some() {
        // It may do something else than the user expects.
        crate::eprintln!("Using `{name}` with the changes in {}.", saved.file.display());
    }
    if run.get_flag("verbose") {
        // Not on standard output, which can be meant for another program.
        crate::eprintln!("$ {}", gitter_line(&args));
    }
    let off = saved.options.iter().filter(|(_, value)| value.as_bool() == Some(false));
    Some((args, off.map(|(name, _)| name.clone()).collect()))
}

/// The command line of a saved command, together with the options and arguments that were `given`,
/// or what is wrong with it.
pub fn expand(
    saved: &Saved,
    mut given: Vec<(&str, OsString)>,
    mut more: Vec<OsString>,
) -> Result<Vec<OsString>, String> {
    let root = command_without_config();
    let mut options = Vec::new();
    for (key, value) in &saved.options {
        let Some(arg) = option(&root, key) else {
            let names = root.get_arguments().filter_map(Arg::get_long);
            let hint = similar(key, names).map(|name| format!(", did you mean `{name}`?"));
            return Err(format!("unknown option `{key}`{}", hint.unwrap_or_default()));
        };
        let is_flag = !arg.get_action().takes_values();
        let argument = as_argument(key, value, is_flag)?;
        match given.iter_mut().find(|(long, _)| long == key) {
            Some((_, filter)) if key == "filter" => {
                let typed = filter.to_string_lossy();
                let typed = typed.trim_start_matches("--filter=");
                let saved = value.as_str().unwrap_or_default();
                *filter = format!("--filter=({saved}) && ({typed})").into();
            }
            Some(_) => {}
            None => options.extend(argument),
        }
    }

    let first = saved.run.first().ok_or("`run` is missing or empty")?;
    let current = alias(first.as_ref()).map_or(first.as_str(), |alias| alias.command);
    let command = root.find_subcommand(current).map(Command::get_name).ok_or_else(|| {
        format!(
            "`{first}` is not a command of gitter; for a program, write [\"exec\", \"{first}\", ...]"
        )
    })?;
    if NOT_SAVED.contains(&command) {
        return Err(format!("cannot run `{first}`"));
    }
    if command == "script" && !more.is_empty() && !saved.run.iter().any(|arg| arg == "--") {
        more.insert(0, "--".into());
    }

    let args = ["gitter".into()].into_iter().chain(given.into_iter().map(|(_, arg)| arg));
    Ok(args
        .chain(options)
        .chain(saved.run.iter().map(OsString::from))
        .chain(more)
        .collect())
}

/// An option that applies to more than one command. The color is needed before this is read.
fn option<'a>(root: &'a Command, name: &str) -> Option<&'a Arg> {
    root.get_arguments()
        .find(|arg| arg.get_long() == Some(name) && !is_special(name))
}

/// The names of the options that a saved command can set: the flags, or those with a value.
pub fn savable_options(flags: bool) -> Vec<String> {
    let root = command_without_config();
    root.get_arguments()
        .filter(|arg| arg.get_action().takes_values() != flags)
        .filter_map(Arg::get_long)
        .filter(|name| !is_special(name))
        .map(String::from)
        .collect()
}

fn is_special(name: &str) -> bool {
    ["color", "help", "version"].contains(&name)
}

/// The option as an argument, if it was on the command line.
fn given(arg: &Arg, matches: [&ArgMatches; 2]) -> Option<OsString> {
    let id = arg.get_id().as_str();
    let matches = matches.into_iter().find(|matches| {
        matches.try_contains_id(id).is_ok()
            && matches.value_source(id) == Some(ValueSource::CommandLine)
    })?;
    let mut text = OsString::from(format!("--{}", arg.get_long()?));
    if arg.get_action().takes_values() {
        text.push("=");
        text.push(matches.get_raw(id)?.next_back()?);
    }
    Some(text)
}

fn find(name: &str) -> &'static Saved {
    // A mistake in the file was reported before.
    let config = config().ok();
    let commands = config.map(|config| &config.commands);
    if let Some(saved) = commands.and_then(|commands| commands.get(name)) {
        return saved;
    }
    let names = commands.into_iter().flatten().map(|(name, _)| name.as_str());
    let advice = match (similar(name, names), config.map(|config| config.global_commands_file())) {
        (Some(similar), _) => format!("did you mean `gitter run {similar}`?"),
        (None, Some(_)) if commands.is_some_and(|commands| !commands.is_empty()) => {
            "`gitter run` lists them".to_string()
        }
        (None, Some(Some(path))) => format!("save commands in {}", path.display()),
        (None, _) => format!("save commands in {}", config::LOCAL_PATH),
    };
    fail(&format!("no saved command `{name}`"), &advice)
}

fn fail(problem: &str, advice: &str) -> ! {
    print_error!("{}{}", show_controls(problem), tip(&show_controls(advice)));
    std::process::exit(2);
}
