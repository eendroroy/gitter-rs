use crate::cli::gitter::{HelpArgs, HelpTopic, command};
use crate::help::{
    print_completion_help, print_filter_help, print_gitterignore_help, print_placeholder_help,
};
use crate::print_error;
use clap::ValueEnum;
use clap::error::ErrorKind;

pub fn help(args: &HelpArgs) {
    let is_topic = matches!(
        args.topic,
        Some(
            HelpTopic::Placeholders
                | HelpTopic::Gitterignore
                | HelpTopic::Filters
                | HelpTopic::Completions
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
        _ => {}
    }

    let mut root = command();
    let mut command = &mut root;
    if let Some(topic) = args.topic.and_then(|topic| topic.to_possible_value()) {
        command = command.find_subcommand_mut(topic.get_name()).expect("a command of gitter");
    }
    if let Some(name) = &args.subcommand {
        if command.find_subcommand(name).is_none() {
            let path = command.get_bin_name().unwrap_or_default();
            let message = format!("`{path}` has no command `{name}`");
            command.error(ErrorKind::InvalidSubcommand, message).exit();
        }
        command = command.find_subcommand_mut(name).expect("found above");
    }
    if let Err(e) = command.print_help() {
        print_error!("cannot print help: {}", e);
    }
}
