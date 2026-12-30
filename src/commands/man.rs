use crate::cli::args::ManArgs;
use crate::cli::command_without_config;
use crate::contract::{Outcome, Stop, View};
use crate::print::{Columns, Mark, Report};
use crate::style::{reason, tip};
use clap::Command;
use clap_mangen::Man;
use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

/// Prints the page of `gitter`, or writes those of all commands to a directory. They show the
/// defaults of the program, not those of the user, as a package may contain them. A relative directory
/// is below `base`.
pub fn man(base: &Path, view: &View, args: &ManArgs) -> Result<Outcome, Stop> {
    let result = match &args.write {
        Some(directory) if base == Path::new(".") => write(view, args, directory),
        Some(directory) => write(view, args, &base.join(directory)),
        None => print(),
    };
    result.map(|()| Outcome::Good).map_err(Stop::failed)
}

fn print() -> Result<(), String> {
    render(command_without_config())
        .and_then(|page| io::stdout().write_all(&page))
        .map_err(|e| format!("cannot print the man page: {}", reason(&e)))
}

fn write(view: &View, args: &ManArgs, directory: &Path) -> Result<(), String> {
    let cannot_write =
        |e| format!("cannot write man pages to {}: {}", directory.display(), reason(&e));
    let mut command = command_without_config().disable_help_subcommand(true);
    command.build();
    let mut pages = Vec::new();
    add_pages(command, &mut pages).map_err(cannot_write)?;

    // All are compared before the first one is written.
    let mut unchanged = 0;
    let mut changes: Vec<(Mark, PathBuf, Vec<u8>)> = Vec::new();
    for (name, page) in pages {
        let file = directory.join(name);
        match fs::read(&file) {
            Ok(found) if found == page => unchanged += 1,
            Ok(_) => changes.push((Mark::Replace, file, page)),
            Err(e) if e.kind() == ErrorKind::NotFound => changes.push((Mark::Create, file, page)),
            Err(e) => return Err(cannot_write(e)),
        }
    }
    if !args.force {
        let differ = changes.iter().filter(|(mark, ..)| *mark == Mark::Replace);
        let differ: Vec<_> = differ.map(|(_, file, _)| format!("\n  {}", file.display())).collect();
        if !differ.is_empty() {
            let tip = tip("replace them with --force");
            return Err(format!("nothing was written, as pages differ{}{tip}", differ.concat()));
        }
    }

    let marks = [Mark::Create, Mark::Replace];
    let mut report = Report::new(view, Columns::default(), &marks, args.dry_run);
    if !args.dry_run {
        fs::create_dir_all(directory).map_err(cannot_write)?;
    }
    for (mark, file, page) in &changes {
        if !args.dry_run {
            fs::write(file, page).map_err(cannot_write)?;
        }
        report.row(*mark, &file.display().to_string());
    }
    report.count(Mark::Ok, unchanged);
    report.summary("");
    Ok(())
}

/// Adds the name and the text of the page of each command that the help shows.
fn add_pages(command: Command, pages: &mut Vec<(String, Vec<u8>)>) -> io::Result<()> {
    for below in command.get_subcommands().filter(|below| !below.is_hide_set()) {
        add_pages(below.clone(), pages)?;
    }
    let name = Man::new(command.clone()).get_filename();
    pages.push((name, render(command)?));
    Ok(())
}

fn render(command: Command) -> io::Result<Vec<u8>> {
    let mut page = Vec::new();
    Man::new(command).render(&mut page)?;
    Ok(page)
}
