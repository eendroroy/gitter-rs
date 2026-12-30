//! `gitter help`: explains a command, or a topic that has a file here.

mod print_completion_help;
mod print_config_help;
mod print_filter_help;
mod print_gitterignore_help;
mod print_placeholder_help;

use crate::cli::args::{HelpArgs, HelpTopic};
use crate::cli::command;
use clap::ValueEnum;
use clap::error::ErrorKind;
use print_completion_help::print_completion_help;
use print_config_help::print_config_help;
use print_filter_help::print_filter_help;
use print_gitterignore_help::print_gitterignore_help;
use print_placeholder_help::print_placeholder_help;

pub fn help(args: &HelpArgs) {
    let is_topic = matches!(
        args.topic,
        Some(
            HelpTopic::Placeholders
                | HelpTopic::Gitterignore
                | HelpTopic::Filters
                | HelpTopic::Completions
                | HelpTopic::Config
        )
    );
    if let (true, Some(topic), Some(word)) = (is_topic, args.topic, &args.subcommand) {
        let topic = topic.to_possible_value().expect("no topic is skipped");
        let message = format!("`{}` is a topic, and `{word}` cannot follow it", topic.get_name());
        let mut root = command();
        let help = root.find_subcommand_mut("help").expect("a command of gitter");
        help.error(ErrorKind::UnknownArgument, message).exit();
    }
    match args.topic {
        Some(HelpTopic::Placeholders) => return print_placeholder_help(),
        Some(HelpTopic::Gitterignore) => return print_gitterignore_help(),
        Some(HelpTopic::Filters) => return print_filter_help(),
        Some(HelpTopic::Completions) => return print_completion_help(),
        Some(HelpTopic::Config) => return print_config_help(),
        _ => {}
    }

    let mut root = command();
    let topic = args.topic.and_then(|topic| topic.to_possible_value());
    let path: Vec<&str> = topic.iter().map(|topic| topic.get_name()).collect();
    if let (Some(name), Some(topic)) = (&args.subcommand, path.first()) {
        let command = root.find_subcommand_mut(topic).expect("a command of gitter");
        if command.find_subcommand(name).is_none() {
            let path = command.get_bin_name().unwrap_or_default();
            let message = format!("`{path}` has no command `{name}`");
            command.error(ErrorKind::InvalidSubcommand, message).exit();
        }
    }
    // The same as `gitter <COMMAND> --help`, for which clap returns the help as an error.
    let path = path.into_iter().chain(args.subcommand.as_deref());
    match root.try_get_matches_from(["gitter"].into_iter().chain(path).chain(["--help"])) {
        Ok(_) => unreachable!("--help always gives the help"),
        Err(help) => help.exit(),
    }
}
