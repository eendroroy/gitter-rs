//! Looks for all mistakes in the configuration files, for `gitter run --check`.

use super::files::{LOCAL_PATH, path, read_all};
use super::{Config, Saved};
use crate::placeholder::processor::unknown_placeholders;
use crate::repository::sort::check_sort;
use clap::Command;
use std::path::{Path, PathBuf};
use toml::Value;

/// Both files with all mistakes in them, or `None` for one that is not there. This is stricter than
/// what stops a command: it also looks into saved commands, and for unknown placeholders.
/// `check_saved` returns what is wrong with a saved command.
pub fn check(
    options: &Command,
    check_saved: impl Fn(&Saved) -> Vec<String>,
) -> Vec<(PathBuf, Option<Vec<String>>)> {
    let read = |path: &Path| match read_all(options, path) {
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

/// What is wrong with the value of `sort` or `info-template`.
pub fn check_template(name: &str, value: &str) -> Option<String> {
    if name == "sort"
        && let Err(problem) = check_sort(value)
    {
        return Some(format!("invalid sort order: {problem}"));
    }
    let unknown = unknown_placeholders(value);
    let word = if unknown.len() == 1 { "placeholder" } else { "placeholders" };
    (!unknown.is_empty()).then(|| format!("unknown {word} {} in `{name}`", unknown.join(", ")))
}

/// The problem in an error of clap, without the usage and tips below it.
pub fn first_line(error: &clap::Error) -> String {
    let message = error.to_string();
    let first = message.lines().next().unwrap_or_default();
    first.trim_start_matches("error: ").to_string()
}
