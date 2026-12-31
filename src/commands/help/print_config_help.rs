use crate::cli::{CLAP_STYLE, savable_options};
use crate::config::{self, LOCAL_PATH};
use crate::print;
use std::path::Path;

macro_rules! config_template {
    () => {
"\
{header}Configuration File{header:#}

{usage}Location:{usage:#}
  {literal}{LOCAL_PATH}{literal:#} in the current directory{local_state}
  {literal}{path}{literal:#}{state}
  The first one wins, and what it does not set comes from the second. The format is TOML.
  {literal}gitter run --init{literal:#} creates the second one with all defaults, and
  {literal}gitter run --init --local{literal:#} the first one with examples.
  {literal}gitter run --check{literal:#} looks for mistakes in both.

{header}Without the second file:{header:#}
  {literal}[local.config]{literal:#}                 only in the first file, and not read from the second
  {literal}ignore-global = true{literal:#}           ignore all of the second file
  {literal}ignore-global = [\"defaults\"]{literal:#}   ignore some sections of it (possible: {sections})

{header}What the terminal can show:{header:#}
  {literal}[display]{literal:#}
  {literal}unicode = false{literal:#}                only ASCII in what `gitter` draws, such as trees and progress

{header}Defaults:{header:#}
  {literal}[defaults]{literal:#}
  {literal}max-depth = 4{literal:#}
  {literal}sort = \"name\"{literal:#}

  Possible: {defaults}.
  An option on the command line comes first, then a saved command, and then these.
  {literal}--no-defaults{literal:#} ignores all defaults.

{header}Defaults for one command:{header:#}
  {literal}[defaults.list]{literal:#}
  {literal}long = true{literal:#}
  {literal}[defaults.meta.sync]{literal:#}
  {literal}jobs = 8{literal:#}

  They come before the defaults for all commands. Possible:
{command_defaults}

  In the first file, which can come from someone else, {literal}fetch = true{literal:#} and the {literal}file{literal:#} of
  {literal}meta{literal:#} are not possible. The commands that run in the repositories do not get any of these.

{header}Saved commands:{header:#}
  {literal}[commands.update]{literal:#}
  {literal}about = \"Pull everything that is clean and behind\"{literal:#}
  {literal}filter = \"behind: && !dirty:\"{literal:#}
  {literal}jobs = 8{literal:#}
  {literal}run = [\"git\", \"pull\", \"--ff-only\"]{literal:#}

  {literal}gitter run update{literal:#} runs it, and {literal}gitter run{literal:#} lists all.
  {literal}run{literal:#} is what follows `gitter`, with each argument on its own. It is required.
  {literal}about{literal:#} is the text for the list.

{header}Options of saved commands:{header:#}
  With a text or a number:
    {with_value}
  With true or false:
    {flags}
  Options that only one command has, such as --fetch, go into {literal}run{literal:#}.
"
    };
}

pub fn print_config_help() {
    let header = CLAP_STYLE.get_header();
    let usage = CLAP_STYLE.get_usage();
    let literal = CLAP_STYLE.get_literal();
    let path = config::path();
    let state_of = |path: &Path| if path.exists() { "" } else { " (not there yet)" };
    let state = path.as_deref().map_or("", state_of);
    let path = path.map_or("no home directory found".into(), |path| path.display().to_string());
    let list = |flags| lines(&savable_options(flags));

    print!(
        config_template!(),
        header = header,
        usage = usage,
        literal = literal,
        path = path,
        state = state,
        LOCAL_PATH = LOCAL_PATH,
        local_state = state_of(Path::new(LOCAL_PATH)),
        sections = config::SECTIONS.join(", "),
        defaults = config::DEFAULTS.join(", "),
        command_defaults = command_defaults(),
        with_value = list(false),
        flags = list(true),
    );
}

/// The options that each command can have a default for. Commands with the same ones share a line.
fn command_defaults() -> String {
    let mut groups: Vec<(Vec<String>, &[&str])> = Vec::new();
    for (command, options) in config::COMMAND_DEFAULTS {
        let command = command.replace(' ', ".");
        match groups.iter_mut().find(|(_, others)| *others == options) {
            Some((commands, _)) => commands.push(command),
            None => groups.push((vec![command], options)),
        }
    }
    let lines = groups.iter().map(|(commands, options)| {
        let options: Vec<_> = options.iter().map(|name| name.to_string()).collect();
        format!("  {}:\n    {}", commands.join(", "), lines(&options))
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// The names, a few on each line.
fn lines(names: &[String]) -> String {
    names
        .chunks(6)
        .map(|names| names.join(", "))
        .collect::<Vec<_>>()
        .join(",\n    ")
}
