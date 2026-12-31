//! The options that the configuration files can set for a command, and which values they take.

use super::check::first_line;
use super::{Config, LOCAL_PATH};
use crate::style::show_controls;
use crate::workspace::sort::sort_names;
use clap::Command;
use std::collections::BTreeMap;
use std::ffi::OsString;
use toml::{Table, Value};

/// The options that `[defaults]` can set. A forgotten default for others could change
/// where commands run.
pub const DEFAULTS: [&str; 4] = ["max-depth", "info-template", "sort", "align"];

/// The options that `[defaults.<COMMAND>]` can set. Those that choose repositories, delete something
/// or overwrite something are left out: a forgotten default must not change what is lost, or where
/// commands run. Only `list` can have `worktrees`, as it runs nothing.
pub const COMMAND_DEFAULTS: [(&str, &[&str]); 10] = [
    (
        "list",
        &[
            "long",
            "tree",
            "json",
            "fetch",
            "jobs",
            "timeout",
            "worktrees",
            "max-depth",
            "sort",
            "reverse",
            "info-template",
            "align",
        ],
    ),
    ("git", &RUN_DEFAULTS),
    ("exec", &RUN_DEFAULTS),
    ("script", &RUN_DEFAULTS),
    ("tidy", &["fetch", "jobs", "timeout", "max-depth", "sort", "reverse", "align"]),
    ("meta", &["file"]),
    (
        "meta status",
        &["json", "fetch", "jobs", "timeout", "max-depth", "sort", "reverse", "align"],
    ),
    ("meta list", &["json", "align"]),
    ("meta sync", &["jobs", "no-checkout", "align"]),
    ("meta dump", &["max-depth", "sort", "reverse", "align"]),
];

/// The same for all commands that run something in each repository.
const RUN_DEFAULTS: [&str; 12] = [
    "jobs",
    "fail-fast",
    "timeout",
    "plain",
    "quiet",
    "show-info",
    "show-command",
    "max-depth",
    "sort",
    "reverse",
    "info-template",
    "align",
];

/// The output formats, of which there can be only one.
pub(super) const FORMATS: [&str; 3] = ["long", "tree", "json"];

/// Takes the sections for one command out of `[defaults]`, and adds the mistakes in them to
/// `problems`. `options` is the command line, which knows the values that each option takes.
pub(super) fn take_command_defaults(
    options: &Command,
    defaults: &mut Table,
    problems: &mut Vec<String>,
) -> BTreeMap<String, Table> {
    let is_section =
        |(name, value): &(String, Value)| value.is_table() && !DEFAULTS.contains(&name.as_str());
    let (mut sections, others): (Vec<_>, Vec<_>) =
        std::mem::take(defaults).into_iter().partition(is_section);
    defaults.extend(others);

    let mut checked = BTreeMap::new();
    while let Some((command, value)) = sections.pop() {
        let Value::Table(mut table) = value else { continue };
        let section = format!("[defaults.{}]", command.replace(' ', "."));
        let known = COMMAND_DEFAULTS.iter().find(|(name, _)| *name == command);
        let Some((_, possible)) = known else {
            let names = COMMAND_DEFAULTS.map(|(name, _)| name.replace(' ', "."));
            problems.push(format!("{section} is not for one of {}", names.join(", ")));
            continue;
        };
        if command == "meta" {
            let (below, own): (Vec<_>, Vec<_>) =
                table.into_iter().partition(|(_, value)| value.is_table());
            sections.extend(below.into_iter().map(|(name, value)| (format!("meta {name}"), value)));
            table = own.into_iter().collect();
        }
        table.retain(|name, value| {
            let result = if possible.contains(&name) {
                check_command_default(options, &command, &section, name, value)
            } else {
                Err(format!("`{name}` in {section} is not one of {}", possible.join(", ")))
            };
            result.map_err(|problem| problems.push(problem)).is_ok()
        });
        let formats: Vec<_> = is_on(&table).filter(|name| FORMATS.contains(name)).collect();
        if let [one, other, ..] = formats[..] {
            problems.push(format!("in {section}, `{one}` and `{other}` are different formats"));
        }
        checked.insert(command, table);
    }
    checked
}

fn check_command_default(
    options: &Command,
    command: &str,
    section: &str,
    name: &str,
    value: &Value,
) -> Result<(), String> {
    let is_flag = is_flag(options, command, name);
    as_argument(name, value, is_flag).map_err(|problem| format!("in {section}, {problem}"))?;
    // Only a common option can have a value that is not valid. `file` takes any text.
    if !is_flag && name != "file" {
        check_value(options, section, name, value)?;
    }
    Ok(())
}

/// Returns the value as text, if the option takes it.
pub(super) fn check_default(
    options: &Command,
    name: &str,
    value: &Value,
) -> Result<String, String> {
    if !DEFAULTS.contains(&name) {
        return Err(format!("`{name}` in [defaults] is not one of {}", DEFAULTS.join(", ")));
    }
    check_value(options, "[defaults]", name, value)
}

/// Returns the value as text, if the common option with this name takes it.
fn check_value(
    options: &Command,
    section: &str,
    name: &str,
    value: &Value,
) -> Result<String, String> {
    let text = as_text(value).ok_or_else(|| format!("`{name}` needs a text or a number"))?;
    if name == "sort" && !text.contains('{') && !sort_names().any(|name| name == text) {
        return Err(format!("in {section}, invalid sort order: {text}"));
    }
    let args = ["gitter".to_string(), format!("--{name}={text}"), "list".to_string()];
    match options.clone().try_get_matches_from(args) {
        Ok(_) => Ok(text),
        Err(e) => Err(format!("in {section}, {}", first_line(&e))),
    }
}

/// Whether an option of this command, or a common one, takes no value.
fn is_flag(root: &Command, command: &str, option: &str) -> bool {
    let own = command.split(' ').try_fold(root, |command, name| command.find_subcommand(name));
    let mut options = own.into_iter().chain([root]).flat_map(|command| command.get_arguments());
    options
        .find(|arg| arg.get_long() == Some(option))
        .is_some_and(|arg| !arg.get_action().takes_values())
}

/// The flags that are on.
pub(super) fn is_on(defaults: &Table) -> impl Iterator<Item = &str> {
    defaults
        .iter()
        .filter(|(_, value)| value.as_bool() == Some(true))
        .map(|(name, _)| name.as_str())
}

/// Whether two options of a command do not go together: there is only one format, and `--json` and
/// `--long` have no lines about each repository that others could change. `meta` takes both. `--group`
/// has lines of its own, and `--hide-empty` needs those that `--plain` turns off.
pub fn at_odds(command: &str, one: &str, other: &str) -> bool {
    const LINES: [&str; 5] = ["info-template", "align", "show-info", "show-command", "quiet"];
    const NOT_IN_GROUPS: [&str; 4] = ["info-template", "show-info", "show-command", "plain"];
    let is_meta = command.split(' ').next() == Some("meta");
    let has_no_lines = |name: &str| !is_meta && ["json", "long"].contains(&name);
    (one != other && FORMATS.contains(&one) && FORMATS.contains(&other))
        || (has_no_lines(one) && LINES.contains(&other))
        || (has_no_lines(other) && LINES.contains(&one))
        || (one == "group" && NOT_IN_GROUPS.contains(&other))
        || (one == "hide-empty" && other == "plain")
}

/// The local file can come from someone else, with repositories whose Git configuration names a program
/// that `git fetch` runs. And `meta dump --replace` overwrites the `file`.
pub(super) fn refuse_unsafe_defaults(
    defaults: &mut BTreeMap<String, Table>,
    problems: &mut Vec<String>,
) {
    for (command, table) in defaults {
        let section = format!("[defaults.{}]", command.replace(' ', "."));
        table.retain(|name, value| {
            // `fetch = false` turns off the one of the user.
            let is_unsafe = name == "file" || (name == "fetch" && value.as_bool() == Some(true));
            if is_unsafe {
                problems.push(format!("`{name}` in {section} does not work in {LOCAL_PATH}"));
            }
            !is_unsafe
        });
    }
}

/// The template goes to the terminal for each repository. In the file of the user, it can have colors,
/// but a file from someone else must not clear the screen or hide something.
pub(super) fn show_template_controls(config: &mut Config) {
    let commands = config.commands.values_mut().map(|saved| &mut saved.options);
    let tables = config
        .command_defaults
        .values_mut()
        .chain(commands)
        .chain([&mut config.defaults]);
    for table in tables {
        if let Some(Value::String(template)) = table.get_mut("info-template") {
            *template = show_controls(template);
        }
    }
}

/// An option of a saved command as an argument, or `None` for a flag that is off.
pub fn as_argument(name: &str, value: &Value, is_flag: bool) -> Result<Option<OsString>, String> {
    match value {
        Value::Boolean(on) if is_flag => Ok(on.then(|| format!("--{name}").into())),
        _ if is_flag => Err(format!("`{name}` needs true or false")),
        _ => match as_text(value) {
            Some(text) => Ok(Some(format!("--{name}={text}").into())),
            None => Err(format!("`{name}` needs a text or a number")),
        },
    }
}

pub(super) fn as_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Integer(number) => Some(number.to_string()),
        _ => None,
    }
}
