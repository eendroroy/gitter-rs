use crate::IGNORE_FILE;
use crate::cli::command_line::CLAP_STYLE;
use crate::print;

macro_rules! gitterignore_template {
    () => {
"\
{header}Gitterignore File Format{header:#}

{usage}Description:{usage:#}
  A {literal}{IGNORE_FILE}{literal:#} file names repositories that gitter leaves out. Put it in the
  workspace, or in a directory below it. The format is the one of .gitignore.

{header}Patterns:{header:#}
  {literal}name{literal:#}          - Directories with this name, at any depth.
  {literal}/name{literal:#}         - Only the one next to the file. {literal}./name{literal:#} is the same.
  {literal}path/to/repo{literal:#}  - This path, from the directory of the file.
  {literal}prefix*{literal:#}       - Names that start with this. {literal}?{literal:#} is one character, {literal}[a-z]{literal:#} one of these.
  {literal}dir_name/*{literal:#}    - Everything in this directory.
  {literal}dir/**/name{literal:#}   - This name anywhere below the directory.
  {literal}!pattern{literal:#}      - Brings back what a line above has ignored.
  {literal}# text{literal:#}        - A comment.

  The last pattern that matches counts. Everything in an ignored directory is ignored too, and
  cannot be brought back. So to keep only some repositories, ignore the contents:

  {literal}vendor/*{literal:#}
  {literal}!vendor/ours{literal:#}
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
