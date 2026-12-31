//! The configuration files: saved commands, and defaults for some options.
//!
//! The one in the current directory wins over the one of the user, setting by setting, also within a
//! saved command. It can come from someone else, so its commands run only through `gitter run`, and it is
//! never searched for in other directories.
//!
//! Only `cli` knows the options of `gitter`. It passes them in as a `Command`, to check the values.

mod check;
mod defaults;
mod examples;
mod files;

pub use check::{check, check_template, first_line};
use clap::Command;
pub use defaults::{COMMAND_DEFAULTS, DEFAULTS, as_argument, at_odds};
pub use examples::{global_example, local_example};
pub use files::{LOCAL_PATH, SECTIONS, path, user_directory};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use toml::{Table, Value};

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
    display: Display,
    defaults: Table,
    /// The sections of `defaults` for one command, such as `list` or `meta sync`.
    #[serde(skip)]
    command_defaults: BTreeMap<String, Table>,
    pub commands: BTreeMap<String, Saved>,
}

/// `[display]`, about what the terminal can show. These are no defaults of options, so
/// `--no-defaults` keeps them.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Display {
    /// Whether `gitter` may use characters that are not ASCII.
    unicode: Option<bool>,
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

static CONFIG: OnceLock<Result<Config, String>> = OnceLock::new();

/// The configuration, empty without a file, or a message about a mistake in it. The first call reads
/// the files, and checks them with the command line that `options` returns.
pub fn config(options: fn() -> Command) -> Result<&'static Config, &'static str> {
    let config = CONFIG.get_or_init(|| files::load(&options()));
    config.as_ref().map_err(String::as_str)
}

impl Config {
    fn ignores_global(&self, section: &str) -> bool {
        match &self.ignore_global {
            Some(Value::Boolean(all)) => *all,
            Some(Value::Array(names)) => names.iter().any(|name| name.as_str() == Some(section)),
            _ => false,
        }
    }

    /// Whether `gitter` may draw with characters that are not ASCII.
    pub fn allows_unicode(&self) -> bool {
        self.display.unicode.unwrap_or(true)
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
        sections
            .filter_map(|name| self.command_defaults.get(name))
            .flatten()
            .filter_map(|(name, value)| {
                // Checked when the file was read: flags are true or false, and other options never are.
                // So only a flag that is off gives nothing.
                let argument = as_argument(name, value, value.is_bool()).ok()??;
                Some((name.as_str(), argument))
            })
            .collect()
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
