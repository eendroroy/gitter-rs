use super::command::{command_without_config, config};
use super::defaults::with_defaults;
use super::saved::saved_command_line;
use super::unused::{merge_how, reject_unused};
use super::{ColorChoice, Gitter, command};
use crate::config::ignore_defaults;
use crate::print_error;
use crate::style::{show_controls, tip};
use clap::error::{ContextKind, ContextValue, Error, ErrorKind};
use clap::{Arg, ArgMatches, Command, FromArgMatches, ValueEnum};
use std::any::TypeId;
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::OnceLock;

static COMMAND_LINE: OnceLock<Vec<OsString>> = OnceLock::new();

/// The arguments that count: for `gitter run`, those that the saved command stands for.
pub fn argv() -> &'static [OsString] {
    COMMAND_LINE.get().map_or(&[], Vec::as_slice)
}

/// Parses the command line, or exits with a message.
pub fn parse_args(args: impl IntoIterator<Item = OsString>) -> Gitter {
    let args: Vec<OsString> = args.into_iter().collect();
    let (matches, args) = match parse(&args, &[]) {
        matches if let Some((saved, off)) = saved_command_line(&matches) => {
            (parse(&saved, &off), saved)
        }
        matches => (matches, args),
    };
    let mut matches = matches;
    COMMAND_LINE.get_or_init(|| args);
    let path = reject_unused(&matches).unwrap_or_else(|unused| unused.exit());
    let mut cli = Gitter::from_arg_matches_mut(&mut matches).unwrap_or_else(|error| error.exit());
    merge_how(&mut cli, &path).unwrap_or_else(|unused| unused.exit());
    cli.repo.name_main_repos();
    cli
}

/// Parses the arguments, together with the defaults for their command except those that are `off`.
fn parse(args: &[OsString], off: &[String]) -> ArgMatches {
    // Not only once the arguments are parsed, as clap prints help and errors before that.
    let given = Given::read(args);
    anstream::ColorChoice::from(given.color).write_global();
    if given.no_defaults {
        ignore_defaults();
    }
    let mistake = if given.no_repos { None } else { config().err() };
    if let Some(mistake) = mistake.filter(|_| !given.only_info) {
        invalid_config(mistake);
    }
    let parse = |args: &[OsString]| {
        let command = if given.no_repos { command_without_config() } else { command() };
        command.try_get_matches_from(expand_attached_values(args.to_vec()))
    };
    let matches = parse(args).unwrap_or_else(|mut error| {
        // clap repeats what is wrong, which can come from a configuration file.
        let args: Vec<OsString> = args.iter().map(without_controls).collect();
        if let Err(shown) = parse(&args) {
            error = shown;
        }
        if given.for_git {
            add_git_tip(&mut error);
        }
        if error.use_stderr()
            && let Some((index, option)) = command_as_value(&args)
            // The value was taken for a command, whose own errors would hide that it is missing.
            && let Err(mut error) = parse(&args[..index])
        {
            if is_missing_value(&error) {
                add_tip(&mut error, &option, &args[index].to_string_lossy());
            }
            error.exit()
        }
        error.exit()
    });
    if given.no_repos {
        return matches;
    }
    // Something runs after all.
    if let Some(mistake) = mistake {
        invalid_config(mistake);
    }
    match with_defaults(&command(), &matches, args, given.after_command, off) {
        Some(args) => parse(&args).unwrap_or_else(|error| error.exit()),
        None => matches,
    }
}

fn invalid_config(mistake: &str) -> ! {
    print_error!("{}{}", show_controls(mistake), tip("`gitter run --check` lists all mistakes"));
    std::process::exit(2);
}

/// The argument with control characters as text. One that is not Unicode stays, as clap does not show it.
fn without_controls(arg: &OsString) -> OsString {
    arg.to_str().map_or_else(|| arg.clone(), |text| show_controls(text).into())
}

/// What can be read without clap, also if the arguments are not valid.
#[derive(Default)]
struct Given {
    color: ColorChoice,
    /// Everything before the first command goes to git too, if there is none.
    for_git: bool,
    /// Whether the command does not look for repositories, and so has no use for a configuration:
    /// `completion`, `man` or `help`. `gitter run --check` reports its mistakes in another way.
    no_repos: bool,
    /// Whether there is a `--help` or `--version`, which must also work if a configuration file has a
    /// mistake. The help shows the defaults from it, if there is none.
    only_info: bool,
    no_defaults: bool,
    /// The index after the name of the command, or after the program if there is none.
    after_command: usize,
}

impl Given {
    fn read(args: &[OsString]) -> Self {
        let mut command = command();
        let mut given = Self {
            for_git: true,
            after_command: 1,
            ..Self::default()
        };
        let mut index = 1;
        let texts = |index: usize| args.get(index).and_then(|arg| arg.to_str());
        while let Some(text) = texts(index).filter(|text| *text != "--") {
            index += 1;
            let color = match read(&command, text) {
                Next::Subcommand(subcommand) => {
                    command = *subcommand;
                    given.after_command = index;
                    given.for_git = command.get_name() == "git";
                    given.no_repos |= ["completion", "man", "help"].contains(&command.get_name());
                    None
                }
                Next::OptionAndValue(option) => {
                    index += 1;
                    texts(index - 1).filter(|_| option.get_id() == "color")
                }
                Next::Option => {
                    given.no_defaults |= text == "--no-defaults";
                    given.only_info |= ["-h", "--help", "-V", "--version"].contains(&text);
                    given.no_repos |= text == "--check" && command.get_name() == "run";
                    text.strip_prefix("--color=")
                }
                Next::Expanded(_) => None,
                // The rest belongs to git, a program or a snippet.
                Next::Rest if command.get_positionals().any(Arg::is_trailing_var_arg_set) => break,
                Next::Rest => None,
            };
            // clap reports an invalid value.
            if let Some(color) = color.and_then(|text| ColorChoice::from_str(text, false).ok()) {
                given.color = color;
            }
        }
        given
    }
}

/// `-c` is also an option of git, which takes a setting: `gitter -c color.ui=never log`.
fn add_git_tip(error: &mut Error) {
    let command = command();
    let Some(option) = command.get_arguments().find(|arg| arg.get_short() == Some('c')) else {
        return;
    };
    if error.get(ContextKind::InvalidArg) == Some(&shown(option))
        && let Some(ContextValue::String(value)) = error.get(ContextKind::InvalidValue)
        && value.contains('=')
    {
        let tip = format!("for the option of git, write `gitter -- -c {value} …`");
        error.insert(ContextKind::Suggested, ContextValue::StyledStrs(vec![tip.into()]));
    }
}

/// An option as clap writes it in an error.
fn shown(arg: &Arg) -> ContextValue {
    ContextValue::String(arg.to_string())
}

/// Before the command, clap takes a value that is the name of a command for that command, and the
/// option is left without one: `gitter -C script ls`. Returns the option and where its value is.
fn command_as_value(args: &[OsString]) -> Option<(usize, Arg)> {
    let command = command();
    let mut index = 1;
    loop {
        match read(&command, args.get(index)?.to_str()?) {
            Next::Option | Next::Expanded(_) => index += 1,
            Next::OptionAndValue(option) => {
                let value = args.get(index + 1)?;
                if command.find_subcommand(value).is_some() {
                    return Some((index + 1, *option));
                }
                index += 2;
            }
            Next::Subcommand(_) | Next::Rest => return None,
        }
    }
}

fn is_missing_value(error: &Error) -> bool {
    error.kind() == ErrorKind::InvalidValue
        && matches!(error.get(ContextKind::InvalidValue), Some(ContextValue::String(value)) if value.is_empty())
}

/// Says how to write the value, unless it is for a number or has names of its own.
fn add_tip(error: &mut Error, option: &Arg, value: &str) {
    let kind = option.get_value_parser().type_id();
    let free = kind == TypeId::of::<String>() || kind == TypeId::of::<PathBuf>();
    let any = free && option.get_possible_values().is_empty();
    if let Some(long) = option.get_long().filter(|_| any) {
        let tip =
            format!("`{value}` is a command; to use it as the value, write `--{long}={value}`");
        error.insert(ContextKind::Suggested, ContextValue::StyledStrs(vec![tip.into()]));
    }
}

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
enum Next {
    Subcommand(Box<Command>),
    Option,
    OptionAndValue(Box<Arg>),
    Expanded(Vec<String>),
    /// Not an option of `gitter`, and nothing after it needs a change.
    Rest,
}

fn read(command: &Command, text: &str) -> Next {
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
