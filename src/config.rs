//! The configuration files: saved commands, and defaults for some options.
//!
//! The one in the current directory wins over the one of the user, setting by setting, also within a
//! saved command. It can come from someone else, so its commands run only through `gitter run`, and it is
//! never searched for in other directories.

use crate::cli::gitter::command_without_variables;
use crate::repository::sort::sort_names;
use crate::style::reason;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use toml::{Table, Value};

/// The options that `[defaults]` can set: those that also have a variable.
pub const DEFAULTS: [&str; 4] = ["max-depth", "info-template", "sort", "align"];

/// The file in the current directory.
pub const LOCAL_PATH: &str = ".gitter/config.toml";

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    defaults: Table,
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
    let mut config = path().map(|path| read(&path)).transpose()?.unwrap_or_default();
    let local = read(Path::new(LOCAL_PATH))?;
    config.defaults.extend(local.defaults);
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
    let content = match std::fs::read_to_string(path) {
        Ok(content) => content,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Config::default()),
        Err(e) => return Err(format!("cannot read {}: {}", path.display(), reason(&e))),
    };
    let invalid = |e: String| format!("invalid configuration {}: {}", path.display(), e.trim_end());
    let mut config: Config = toml::from_str(&content).map_err(|e| invalid(e.to_string()))?;
    for (name, value) in &mut config.defaults {
        *value = Value::String(check_default(name, value).map_err(invalid)?);
    }
    for saved in config.commands.values_mut() {
        saved.file = path.to_path_buf();
    }
    Ok(config)
}

/// Returns the value as text, if the option takes it.
fn check_default(name: &str, value: &Value) -> Result<String, String> {
    if !DEFAULTS.contains(&name) {
        return Err(format!("`{name}` in [defaults] is not one of {}", DEFAULTS.join(", ")));
    }
    let text = as_text(value).ok_or_else(|| format!("`{name}` needs a text or a number"))?;
    if name == "sort" && !text.contains('{') && !sort_names().any(|name| name == text) {
        return Err(format!("in [defaults], invalid sort order: {text}"));
    }
    let args = ["gitter".to_string(), format!("--{name}={text}"), "list".to_string()];
    match command_without_variables().try_get_matches_from(args) {
        Ok(_) => Ok(text),
        Err(e) => {
            let message = e.to_string();
            let first = message.lines().next().unwrap_or_default();
            Err(format!("in [defaults], {}", first.trim_start_matches("error: ")))
        }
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
    /// The default for the option with this long name.
    pub fn default_for(&self, option: &str) -> Option<&str> {
        self.defaults.get(option)?.as_str()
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
