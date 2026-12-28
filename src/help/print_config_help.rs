use crate::cli::gitter::{CLAP_STYLE, savable_options};
use crate::config;
use anstream::print;

macro_rules! config_template {
    () => {
"\
{header}Configuration File{header:#}

{usage}Location:{usage:#}
  {literal}{path}{literal:#}{state}
  You create it yourself; gitter never writes to it. Its format is TOML.

{header}Defaults:{header:#}
  {literal}[defaults]{literal:#}
  {literal}max-depth = 4{literal:#}
  {literal}sort = \"name\"{literal:#}

  Possible: {defaults}.
  An option on the command line comes first, then a saved command, then the variable
  (such as GITTER_SORT), and then this file.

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
    let state = match &path {
        Some(path) if !path.exists() => " (not there yet)",
        _ => "",
    };
    let path = path.map_or("no home directory found".into(), |path| path.display().to_string());
    let list = |flags| lines(&savable_options(flags));

    print!(
        config_template!(),
        header = header,
        usage = usage,
        literal = literal,
        path = path,
        state = state,
        defaults = config::DEFAULTS.join(", "),
        with_value = list(false),
        flags = list(true),
    );
}

/// The names, a few on each line.
fn lines(names: &[String]) -> String {
    names
        .chunks(6)
        .map(|names| names.join(", "))
        .collect::<Vec<_>>()
        .join(",\n    ")
}
