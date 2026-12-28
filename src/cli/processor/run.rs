use crate::cli::processor::helper::command_line;
use crate::config::{self, LOCAL_PATH};
use crate::style::{display_width, padding};
use anstream::{eprintln, println};
use colored::Colorize;

/// Lists the saved commands. With a name, `parse_args` has already put in what it stands for.
pub fn run() {
    // A mistake in a file was reported before.
    let Ok(config) = config::config() else { return };
    let commands = &config.commands;
    if commands.is_empty() {
        let user = config.global_commands_file().map(|path| format!(" or {}", path.display()));
        eprintln!("No saved commands in {LOCAL_PATH}{}.", user.unwrap_or_default());
        return;
    }
    let width = commands.keys().map(|name| display_width(name)).max().unwrap_or(0);
    for (name, saved) in commands {
        let text = match (&saved.about, saved.run.split_first()) {
            (Some(about), _) => about.clone(),
            (None, Some((first, args))) => command_line(first, args),
            (None, None) => String::new(),
        };
        let place = if saved.is_local() {
            format!("  ({LOCAL_PATH})").dimmed().to_string()
        } else {
            String::new()
        };
        println!("{}{}  {text}{place}", name.blue().bold(), padding(name, width));
    }
}
