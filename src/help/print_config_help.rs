use crate::cli::gitter::{CLAP_STYLE, savable_options};
use crate::config::{self, LOCAL_PATH};
use anstream::print;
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

{header}Without the second file:{header:#}
  {literal}ignore-global = true{literal:#}           at the top of the first file: ignore all of it
  {literal}ignore-global = [\"defaults\"]{literal:#}   ignore some sections of it (possible: {sections})

{header}Defaults:{header:#}
  {literal}[defaults]{literal:#}
  {literal}max-depth = 4{literal:#}
  {literal}sort = \"name\"{literal:#}

  Possible: {defaults}.
  An option on the command line comes first, then a saved command, and then these.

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
