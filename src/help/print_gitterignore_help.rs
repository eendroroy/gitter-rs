use crate::IGNORE_FILE;
use crate::cli::gitter::CLAP_STYLE;
use anstream::print;

macro_rules! gitterignore_template {
    () => {
"\
{header}Gitterignore File Format{header:#}

{usage}Description:{usage:#}
  The {literal}{IGNORE_FILE}{literal:#} file specifies repositories to be ignored by gitter.
  Each line is a pattern. Empty lines and lines starting with {literal}#{literal:#} are comments.
  All paths are relative to the {IGNORE_FILE} file.

{header}Patterns:{header:#}
  Patterns are interpreted based on their format:

  {literal}path/to/repo{literal:#}  - Ignores repositories with exactly this relative path.
  {literal}prefix*{literal:#}       - Ignores repositories whose relative path starts with this prefix.
  {literal}dir_name/*{literal:#}    - Ignores repositories inside this top-level directory.
  {literal}dir_prefix*/*{literal:#} - Ignores repositories inside top-level directories that start with this prefix.
"
    };
}

pub fn print_gitterignore_help() {
    let header = CLAP_STYLE.get_header();
    let usage = CLAP_STYLE.get_usage();
    let literal = CLAP_STYLE.get_literal();

    print!(
        gitterignore_template!(),
        header = header,
        usage = usage,
        literal = literal,
        IGNORE_FILE = IGNORE_FILE
    );
}
