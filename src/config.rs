//! The configuration files: saved commands, and defaults for some options.
//!
//! The one in the current directory wins over the one of the user, setting by setting, also within a
//! saved command. It can come from someone else, so its commands run only through `gitter run`, and it is
//! never searched for in other directories.

use crate::cli::gitter::{check_saved, check_template, command_without_config, first_line};
use crate::cli::processor::show_controls;
use crate::repository::sort::sort_names;
use crate::style::reason;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};
use toml::{Table, Value};

/// The options that `[defaults]` can set. A forgotten default for others could change
/// where commands run.
pub const DEFAULTS: [&str; 4] = ["max-depth", "info-template", "sort", "align"];

/// The options that `[defaults.<COMMAND>]` can set. Those that choose repositories, delete something
/// or overwrite something are left out: a forgotten default must not change what is lost, or where
/// commands run. Only `list` can have `worktrees`, as it runs nothing.
pub const COMMAND_DEFAULTS: [(&str, &[&str]); 11] = [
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
    ("bash", &RUN_DEFAULTS),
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
const FORMATS: [&str; 3] = ["long", "tree", "json"];

/// The parts of a file, for `ignore-global`.
pub const SECTIONS: [&str; 2] = ["defaults", "commands"];

/// The file in the current directory.
pub const LOCAL_PATH: &str = ".gitter/config.toml";

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct Config {
    /// `[local.config]`, about the local file itself. Nobody reads it in the global one.
    local: Option<Value>,
    /// From `[local.config]`: true, or the sections of the global file that do not count.
    #[serde(skip)]
    ignore_global: Option<Value>,
    /// Up to 0.6.1, the setting was here.
    #[serde(rename = "ignore-global")]
    misplaced: Option<Value>,
    defaults: Table,
    /// The sections of `defaults` for one command, such as `list` or `meta sync`.
    #[serde(skip)]
    command_defaults: BTreeMap<String, Table>,
    pub commands: BTreeMap<String, Saved>,
}

/// A command for `gitter run`.
#[derive(Debug, Deserialize)]
pub struct Saved {
    pub about: Option<String>,
    /// What would follow `gitter`, one argument each, so that no shell takes it apart. Empty if it is
    /// missing, as the other file can have it.
    #[serde(default)]
    pub run: Vec<String>,
    /// The file that it comes from.
    #[serde(skip)]
    pub file: PathBuf,
    /// The file of the user, if that has a command with this name too.
    #[serde(skip)]
    pub global: Option<PathBuf>,
    /// Options by their long names, such as `jobs = 8`.
    #[serde(flatten)]
    pub options: Table,
}

static IGNORES_DEFAULTS: AtomicBool = AtomicBool::new(false);

/// For `--no-defaults`: from now on, there are none.
pub fn ignore_defaults() {
    IGNORES_DEFAULTS.store(true, Ordering::Relaxed);
}

static CONFIG: LazyLock<Result<Config, String>> = LazyLock::new(load);

/// The configuration, empty without a file, or a message about a mistake in it.
pub fn config() -> Result<&'static Config, &'static str> {
    CONFIG.as_ref().map_err(String::as_str)
}

/// The file of the user.
pub fn path() -> Option<PathBuf> {
    user_directory("XDG_CONFIG_HOME", ".config", "APPDATA").map(|dir| dir.join("config.toml"))
}

/// The directory of gitter in the one that `variable` names, or else in the usual one.
pub fn user_directory(variable: &str, in_home: &str, on_windows: &str) -> Option<PathBuf> {
    // The specification of these variables says to ignore relative paths, which would lead into
    // the workspace.
    let absolute =
        |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|path| path.is_absolute());
    let usual = || {
        if cfg!(windows) {
            absolute(on_windows)
        } else {
            Some(absolute("HOME")?.join(in_home))
        }
    };
    Some(absolute(variable).or_else(usual)?.join("gitter"))
}

fn load() -> Result<Config, String> {
    let local = read(Path::new(LOCAL_PATH))?;
    // Not even read if nothing of it counts, so that mistakes in it make no difference.
    let is_needed = SECTIONS.iter().any(|section| !local.ignores_global(section));
    let mut config = match path().filter(|_| is_needed) {
        Some(path) => read(&path)?,
        None => Config::default(),
    };
    if local.ignores_global("defaults") {
        config.defaults.clear();
        config.command_defaults.clear();
    }
    if local.ignores_global("commands") {
        config.commands.clear();
    }
    config.ignore_global = local.ignore_global;
    config.defaults.extend(local.defaults);
    for (command, local) in local.command_defaults {
        let defaults = config.command_defaults.entry(command).or_default();
        if is_on(&local).any(|name| FORMATS.contains(&name)) {
            defaults.retain(|name, _| !FORMATS.contains(&name));
        }
        defaults.extend(local);
    }
    for (name, mut saved) in local.commands {
        if let Some(global) = config.commands.remove(&name) {
            saved.fill_from(global);
        }
        config.commands.insert(name, saved);
    }
    Ok(config)
}

/// One file, or an empty configuration if it is not there.
fn read(path: &Path) -> Result<Config, String> {
    let (config, problems) = read_all(path)?.unwrap_or_default();
    match problems.first() {
        None => Ok(config),
        Some(problem) => {
            Err(format!("invalid configuration {}: {}", path.display(), problem.trim_end()))
        }
    }
}

/// What is valid in a file, and all mistakes in it except those in saved commands. `None` if it is
/// not there, and a message if it cannot be read.
fn read_all(path: &Path) -> Result<Option<(Config, Vec<String>)>, String> {
    let content = match std::fs::read_to_string(path) {
        Ok(content) => content,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("cannot read {}: {}", path.display(), reason(&e))),
    };
    let mut config: Config = match toml::from_str(&content) {
        Ok(config) => config,
        Err(e) => return Ok(Some((Config::default(), vec![e.to_string()]))),
    };
    let mut problems = Vec::new();
    if config.misplaced.is_some() {
        problems.push(format!("`ignore-global` only works below [local.config] in {LOCAL_PATH}"));
    }
    if let Some(local) = config.local.take().filter(|_| path == Path::new(LOCAL_PATH)) {
        match local_config(local) {
            Ok(value) => config.ignore_global = value,
            Err(problem) => problems.push(problem),
        }
    }
    config.command_defaults = take_command_defaults(&mut config.defaults, &mut problems);
    if path == Path::new(LOCAL_PATH) {
        refuse_unsafe_defaults(&mut config.command_defaults, &mut problems);
    }
    for (name, value) in std::mem::take(&mut config.defaults) {
        match check_default(&name, &value) {
            Ok(text) => {
                config.defaults.insert(name, Value::String(text));
            }
            Err(problem) => problems.push(problem),
        }
    }
    for saved in config.commands.values_mut() {
        saved.file = path.to_path_buf();
    }
    if path == Path::new(LOCAL_PATH) {
        show_template_controls(&mut config);
    }
    Ok(Some((config, problems)))
}

/// The template goes to the terminal for each repository. In the file of the user, it can have colors,
/// but a file from someone else must not clear the screen or hide something.
fn show_template_controls(config: &mut Config) {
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

/// The local file can come from someone else, with repositories whose Git configuration names a program
/// that `git fetch` runs. And `meta dump --replace` overwrites the `file`.
fn refuse_unsafe_defaults(defaults: &mut BTreeMap<String, Table>, problems: &mut Vec<String>) {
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

/// Both files with all mistakes in them, or `None` for one that is not there. This is stricter than
/// what stops a command: it also looks into saved commands, and for unknown placeholders.
pub fn check() -> Vec<(PathBuf, Option<Vec<String>>)> {
    let read = |path: &Path| match read_all(path) {
        Ok(None) => (Config::default(), None),
        Ok(Some((config, mut problems))) => {
            problems.extend(check_templates(&config));
            (config, Some(problems))
        }
        Err(problem) => (Config::default(), Some(vec![problem])),
    };
    let add_commands = |config: &Config, problems: &mut Option<Vec<String>>| {
        for (name, saved) in &config.commands {
            let found = check_saved(saved).into_iter();
            let found = found.map(|problem| format!("in [commands.{name}], {problem}"));
            problems.get_or_insert_default().extend(found);
        }
    };

    let (mut local, mut local_problems) = read(Path::new(LOCAL_PATH));
    let mut files = Vec::new();
    if let Some(path) = path() {
        let (mut global, mut problems) = read(&path);
        add_commands(&global, &mut problems);
        files.push((path, problems));
        if !local.ignores_global("commands") {
            for (name, saved) in &mut local.commands {
                if let Some(global) = global.commands.remove(name) {
                    saved.fill_from(global);
                }
            }
        }
    }
    add_commands(&local, &mut local_problems);
    files.insert(0, (PathBuf::from(LOCAL_PATH), local_problems));
    files
}

/// Unknown placeholders in the defaults.
fn check_templates(config: &Config) -> Vec<String> {
    let commands = config.command_defaults.iter();
    let commands =
        commands.map(|(name, table)| (format!("[defaults.{}]", name.replace(' ', ".")), table));
    let mut problems = Vec::new();
    for (section, table) in
        [("[defaults]".to_string(), &config.defaults)].into_iter().chain(commands)
    {
        for name in ["info-template", "sort"] {
            let value = table.get(name).and_then(Value::as_str);
            let problem = value.and_then(|value| check_template(name, value));
            problems.extend(problem.map(|problem| format!("in {section}, {problem}")));
        }
    }
    problems
}

/// Returns `ignore-global` from the section `[local.config]`, once it is checked.
fn local_config(local: Value) -> Result<Option<Value>, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Local {
        config: Option<LocalConfig>,
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields, rename_all = "kebab-case")]
    struct LocalConfig {
        ignore_global: Option<Value>,
    }
    let local: Local = local.try_into().map_err(|e: toml::de::Error| format!("in [local], {e}"))?;
    let value = local.config.and_then(|config| config.ignore_global);
    if let Some(value) = &value {
        check_ignore_global(value)?;
    }
    Ok(value)
}

fn check_ignore_global(value: &Value) -> Result<(), String> {
    let is_section = |value: &Value| value.as_str().is_some_and(|name| SECTIONS.contains(&name));
    match value {
        Value::Boolean(_) => Ok(()),
        Value::Array(names) if names.iter().all(is_section) => Ok(()),
        _ => {
            let names = SECTIONS.map(|name| format!("\"{name}\"")).join(", ");
            Err(format!("`ignore-global` needs true, false, or a list with any of {names}"))
        }
    }
}

/// Takes the sections for one command out of `[defaults]`, and adds the mistakes in them to
/// `problems`.
fn take_command_defaults(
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
                check_command_default(&command, &section, name, value)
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

/// The flags that are on.
fn is_on(defaults: &Table) -> impl Iterator<Item = &str> {
    defaults
        .iter()
        .filter(|(_, value)| value.as_bool() == Some(true))
        .map(|(name, _)| name.as_str())
}

fn check_command_default(
    command: &str,
    section: &str,
    name: &str,
    value: &Value,
) -> Result<(), String> {
    let is_flag = is_flag(command, name);
    as_argument(name, value, is_flag).map_err(|problem| format!("in {section}, {problem}"))?;
    // Only a common option can have a value that is not valid. `file` takes any text.
    if !is_flag && name != "file" {
        check_value(section, name, value)?;
    }
    Ok(())
}

/// Whether an option of this command, or a common one, takes no value.
fn is_flag(command: &str, option: &str) -> bool {
    let root = command_without_config();
    let own = command
        .split(' ')
        .try_fold(&root, |command, name| command.find_subcommand(name));
    let mut options = own.into_iter().chain([&root]).flat_map(|command| command.get_arguments());
    options
        .find(|arg| arg.get_long() == Some(option))
        .is_some_and(|arg| !arg.get_action().takes_values())
}

/// Whether two options of a command do not go together: there is only one format, and `--json` and
/// `--long` have no lines about each repository that others could change. `meta` takes both.
pub fn at_odds(command: &str, one: &str, other: &str) -> bool {
    const LINES: [&str; 5] = ["info-template", "align", "show-info", "show-command", "quiet"];
    let is_meta = command.split(' ').next() == Some("meta");
    let has_no_lines = |name: &str| !is_meta && ["json", "long"].contains(&name);
    (one != other && FORMATS.contains(&one) && FORMATS.contains(&other))
        || (has_no_lines(one) && LINES.contains(&other))
        || (has_no_lines(other) && LINES.contains(&one))
}

/// Returns the value as text, if the option takes it.
fn check_default(name: &str, value: &Value) -> Result<String, String> {
    if !DEFAULTS.contains(&name) {
        return Err(format!("`{name}` in [defaults] is not one of {}", DEFAULTS.join(", ")));
    }
    check_value("[defaults]", name, value)
}

/// Returns the value as text, if the common option with this name takes it.
fn check_value(section: &str, name: &str, value: &Value) -> Result<String, String> {
    let text = as_text(value).ok_or_else(|| format!("`{name}` needs a text or a number"))?;
    if name == "sort" && !text.contains('{') && !sort_names().any(|name| name == text) {
        return Err(format!("in {section}, invalid sort order: {text}"));
    }
    let args = ["gitter".to_string(), format!("--{name}={text}"), "list".to_string()];
    match command_without_config().try_get_matches_from(args) {
        Ok(_) => Ok(text),
        Err(e) => Err(format!("in {section}, {}", first_line(&e))),
    }
}

fn as_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Integer(number) => Some(number.to_string()),
        _ => None,
    }
}

impl Saved {
    /// Takes what is not set here from the command with this name in the file of the user.
    fn fill_from(&mut self, global: Saved) {
        self.about = self.about.take().or(global.about);
        if self.run.is_empty() {
            self.run = global.run;
        }
        for (name, value) in global.options {
            self.options.entry(name).or_insert(value);
        }
        self.global = Some(global.file);
    }

    /// Whether it comes from the current directory.
    pub fn is_local(&self) -> bool {
        self.file == Path::new(LOCAL_PATH)
    }
}

impl Config {
    fn ignores_global(&self, section: &str) -> bool {
        match &self.ignore_global {
            Some(Value::Boolean(all)) => *all,
            Some(Value::Array(names)) => names.iter().any(|name| name.as_str() == Some(section)),
            _ => false,
        }
    }

    /// The file for commands that are not only for this directory, unless it does not count here.
    pub fn global_commands_file(&self) -> Option<PathBuf> {
        path().filter(|_| !self.ignores_global("commands"))
    }

    /// The default for the option with this long name.
    pub fn default_for(&self, option: &str) -> Option<&str> {
        if IGNORES_DEFAULTS.load(Ordering::Relaxed) {
            return None;
        }
        self.defaults.get(option)?.as_str()
    }

    /// The defaults for one command, such as `meta sync`, as arguments with their long names. Those
    /// of `meta` count for all commands below it.
    pub fn command_defaults(&self, command: &str) -> Vec<(&str, OsString)> {
        if IGNORES_DEFAULTS.load(Ordering::Relaxed) {
            return Vec::new();
        }
        let above = command.split_once(' ').map(|(above, _)| above);
        let sections = [Some(command), above].into_iter().flatten();
        let defaults = sections.filter_map(|name| Some((name, self.command_defaults.get(name)?)));
        defaults
            .flat_map(|(section, table)| table.iter().map(move |option| (section, option)))
            .filter_map(|(section, (name, value))| {
                // Checked when the file was read, so only a flag that is off gives nothing.
                let argument = as_argument(name, value, is_flag(section, name)).ok()??;
                Some((name.as_str(), argument))
            })
            .collect()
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

/// What `gitter run --init` writes. A test checks that its defaults are the ones of the command line.
pub fn global_example() -> String {
    include_str!("../assets/config/global.toml").to_string()
}

/// What `gitter run --init --local` writes. Its defaults are the usual ones, but
/// they come before those of the user.
pub fn local_example() -> String {
    include_str!("../assets/config/local.toml").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_global_example_has_the_usual_defaults() {
        check_usual_defaults(&global_example());
    }

    #[test]
    fn the_local_example_has_the_usual_defaults() {
        check_usual_defaults(&local_example());
    }

    fn check_usual_defaults(example: &str) {
        let mut example: Config = toml::from_str(example).unwrap();
        let mut problems = Vec::new();
        let commands = take_command_defaults(&mut example.defaults, &mut problems);
        assert!(problems.is_empty(), "{problems:?}");
        // The flags are off, and the numbers of jobs are the ones in `main` and `meta sync`.
        for (command, defaults) in &commands {
            for (name, value) in defaults {
                let usual = match (command.as_str(), name.as_str()) {
                    ("git", "jobs") => Value::Integer(1),
                    ("meta sync", "jobs") => Value::Integer(4),
                    _ => Value::Boolean(false),
                };
                assert_eq!(value, &usual, "{name} of {command} in assets/config");
            }
        }
        let names: Vec<&str> = example.defaults.keys().map(String::as_str).collect();
        let mut expected = DEFAULTS.to_vec();
        expected.sort_unstable();
        assert_eq!(names, expected);

        let root = command_without_config();
        for (name, value) in &example.defaults {
            let option = root.get_arguments().find(|arg| arg.get_long() == Some(name)).unwrap();
            let usual = option.get_default_values()[0].to_str().unwrap();
            assert_eq!(as_text(value).as_deref(), Some(usual), "{name} in assets/config");
        }
    }
}
