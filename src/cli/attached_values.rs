use super::command;
use clap::{Arg, Command};
use std::ffi::OsString;

/// Writes short options with an attached value in their long form: `-d1` as `--max-depth=1`.
///
/// Where arguments may start with a hyphen, clap takes a group of short options for one of them if
/// it contains an unknown letter, which most values do. `gitter -d1 pull` would run `git -d1 pull`.
/// Everything from the first word of a git command, program or snippet on is left as it is.
pub fn expand_attached_values(args: impl IntoIterator<Item = OsString>) -> Vec<OsString> {
    let mut command = command();

    let mut args = args.into_iter();
    let mut expanded: Vec<OsString> = args.next().into_iter().collect();
    while let Some(arg) = args.next() {
        let next = arg.to_str().map_or(Next::Rest, |text| read(&command, text));
        match next {
            Next::Subcommand(subcommand) => {
                command = *subcommand;
                expanded.push(arg);
            }
            Next::Option => expanded.push(arg),
            Next::OptionAndValue(_) => {
                expanded.push(arg);
                expanded.extend(args.next());
            }
            Next::Expanded(options) => expanded.extend(options.into_iter().map(OsString::from)),
            Next::Rest => {
                expanded.push(arg);
                break;
            }
        }
    }
    expanded.extend(args);
    expanded
}

/// What an argument is, and so how to go on after it.
pub(super) enum Next {
    Subcommand(Box<Command>),
    Option,
    OptionAndValue(Box<Arg>),
    Expanded(Vec<String>),
    /// Not an option of `gitter`, and nothing after it needs a change.
    Rest,
}

pub(super) fn read(command: &Command, text: &str) -> Next {
    if let Some(long) = text.strip_prefix("--") {
        let name = long.split('=').next().unwrap_or(long);
        return match command.get_arguments().find(|arg| has_long(arg, name)) {
            Some(arg) if takes_value(arg) && !long.contains('=') => {
                Next::OptionAndValue(Box::new(arg.clone()))
            }
            Some(_) => Next::Option,
            None => Next::Rest,
        };
    }
    match text.strip_prefix('-') {
        Some(group) if !group.is_empty() => read_group(command, group),
        _ => match command.find_subcommand(text) {
            Some(subcommand) => Next::Subcommand(Box::new(subcommand.clone())),
            None => Next::Rest,
        },
    }
}

/// Reads short options that share one hyphen, such as `rd1` for `-r -d 1`.
fn read_group(command: &Command, group: &str) -> Next {
    for (index, letter) in group.char_indices() {
        let Some(arg) = command.get_arguments().find(|arg| arg.get_short() == Some(letter)) else {
            return Next::Rest;
        };
        if !takes_value(arg) {
            continue;
        }
        let value = &group[index + letter.len_utf8()..];
        if value.is_empty() {
            return Next::OptionAndValue(Box::new(arg.clone()));
        }
        let Some(long) = arg.get_long() else {
            return Next::Option;
        };
        let value = value.strip_prefix('=').unwrap_or(value);
        let flags = (index > 0).then(|| format!("-{}", &group[..index]));
        return Next::Expanded(flags.into_iter().chain([format!("--{long}={value}")]).collect());
    }
    Next::Option
}

fn has_long(arg: &Arg, name: &str) -> bool {
    arg.get_long() == Some(name) || arg.get_all_aliases().is_some_and(|all| all.contains(&name))
}

fn takes_value(arg: &Arg) -> bool {
    arg.get_action().takes_values()
}
