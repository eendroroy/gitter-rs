//! Finds, reads and merges the configuration files.

use super::defaults::{
    FORMATS, check_default, is_on, refuse_unsafe_defaults, show_template_controls,
    take_command_defaults,
};
use super::{Config, Display};
use crate::style::reason;
use clap::Command;
use serde::Deserialize;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use toml::Value;

/// The parts of a file, for `ignore-global`.
pub const SECTIONS: [&str; 3] = ["display", "defaults", "commands"];

/// The file in the current directory.
pub const LOCAL_PATH: &str = ".gitter/config.toml";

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

/// What counts in this directory, from both files.
pub(super) fn load(options: &Command) -> Result<Config, String> {
    let local = read(options, Path::new(LOCAL_PATH))?;
    // Not even read if nothing of it counts, so that mistakes in it make no difference.
    let is_needed = SECTIONS.iter().any(|section| !local.ignores_global(section));
    let mut config = match path().filter(|_| is_needed) {
        Some(path) => read(options, &path)?,
        None => Config::default(),
    };
    if local.ignores_global("display") {
        config.display = Display::default();
    }
    if local.ignores_global("defaults") {
        config.defaults.clear();
        config.command_defaults.clear();
    }
    if local.ignores_global("commands") {
        config.commands.clear();
    }
    config.ignore_global = local.ignore_global;
    config.display.unicode = local.display.unicode.or(config.display.unicode);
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
fn read(options: &Command, path: &Path) -> Result<Config, String> {
    let (config, problems) = read_all(options, path)?.unwrap_or_default();
    match problems.first() {
        None => Ok(config),
        Some(problem) => {
            Err(format!("invalid configuration {}: {}", path.display(), problem.trim_end()))
        }
    }
}

/// What is valid in a file, and all mistakes in it except those in saved commands. `None` if it is
/// not there, and a message if it cannot be read.
pub(super) fn read_all(
    options: &Command,
    path: &Path,
) -> Result<Option<(Config, Vec<String>)>, String> {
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
    config.command_defaults = take_command_defaults(options, &mut config.defaults, &mut problems);
    if path == Path::new(LOCAL_PATH) {
        refuse_unsafe_defaults(&mut config.command_defaults, &mut problems);
    }
    for (name, value) in std::mem::take(&mut config.defaults) {
        match check_default(options, &name, &value) {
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
