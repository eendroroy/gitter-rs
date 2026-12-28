use crate::cli::processor::helper::command_line;
use crate::config;
use crate::style::{display_width, padding};
use anstream::{eprintln, println};
use colored::Colorize;

/// Lists the saved commands. With a name, `parse_args` has already put in what it stands for.
pub fn run() {
    let commands = config::config().map(|config| &config.commands).ok();
    let Some(commands) = commands.filter(|commands| !commands.is_empty()) else {
        let place = config::path().map(|path| format!(" in {}", path.display()));
        eprintln!("No saved commands{}.", place.unwrap_or_default());
        return;
    };
    let width = commands.keys().map(|name| display_width(name)).max().unwrap_or(0);
    for (name, saved) in commands {
        let text = match (&saved.about, saved.run.split_first()) {
            (Some(about), _) => about.clone(),
            (None, Some((first, args))) => command_line(first, args),
            (None, None) => String::new(),
        };
        println!("{}{}  {text}", name.blue().bold(), padding(name, width));
    }
}
