use crate::cli::gitter::{ManArgs, RepoArgs, command_without_config};
use crate::print_error;
use crate::style::reason;
use clap_mangen::Man;
use std::io::{self, Write};
use std::path::Path;
use std::{fs, process};

/// Prints the page of `gitter`, or writes those of all commands to a directory. They show the
/// defaults of the program, not those of the user, as a package may contain them.
pub fn man(repo: &RepoArgs, args: &ManArgs) {
    let result = match &args.output {
        Some(directory) => write_all(&repo.directory.join(directory)),
        None => print(),
    };
    if let Err(problem) = result {
        print_error!("{problem}");
        process::exit(1);
    }
}

fn print() -> Result<(), String> {
    let mut page = Vec::new();
    Man::new(command_without_config())
        .render(&mut page)
        .and_then(|()| io::stdout().write_all(&page))
        .map_err(|e| format!("cannot print the man page: {}", reason(&e)))
}

fn write_all(directory: &Path) -> Result<(), String> {
    fs::create_dir_all(directory)
        .and_then(|()| clap_mangen::generate_to(command_without_config(), directory))
        .map_err(|e| format!("cannot write man pages to {}: {}", directory.display(), reason(&e)))
}
