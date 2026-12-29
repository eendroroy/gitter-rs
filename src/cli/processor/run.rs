use crate::cli::gitter::{
    RunArgs, check_saved, command_without_config, config as current_config, expand,
};
use crate::config::{self, LOCAL_PATH};
use crate::print_error;
use crate::style::{
    ERROR, command_line, display_width, gitter_line, padding, reason, show_controls, tip,
};
use anstream::{eprintln, println};
use colored::Colorize;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

/// Lists the saved commands, or creates or checks a configuration file. With a name, `parse_args` has already
/// put in what it stands for.
pub fn run(args: &RunArgs, dry_run: bool) {
    if args.init {
        return create(args.local, dry_run);
    }
    if args.check {
        return check();
    }
    // A mistake in a file was reported before.
    let Ok(config) = current_config() else { return };
    let commands = &config.commands;
    if commands.is_empty() {
        let user = config.global_commands_file().map(|path| format!(" or {}", path.display()));
        let has_file = Path::new(LOCAL_PATH).exists() || config::path().is_some_and(|p| p.exists());
        let advice = if has_file {
            String::new()
        } else {
            tip("`gitter run --init` creates a configuration file").to_string()
        };
        eprintln!("No saved commands in {LOCAL_PATH}{}.{advice}", user.unwrap_or_default());
        return;
    }
    // A name or text on more than one line could look like another command, or like what this one runs.
    let one_line = |name: &str| show_controls(name).replace('\n', "\\n");
    let commands: Vec<_> = commands.iter().map(|(name, saved)| (one_line(name), saved)).collect();
    let width = commands.iter().map(|(name, _)| display_width(name)).max().unwrap_or(0);
    for (name, saved) in &commands {
        let text = match (&saved.about, saved.run.split_first()) {
            (Some(about), _) => {
                show_controls(&about.split_whitespace().collect::<Vec<_>>().join(" "))
            }
            (None, Some((first, args))) => {
                let args: Vec<_> = args.iter().map(|arg| show_controls(arg)).collect();
                command_line(&show_controls(first), &args)
            }
            (None, None) => String::new(),
        };
        let place = if saved.is_local() {
            format!("  ({LOCAL_PATH})").dimmed().to_string()
        } else {
            String::new()
        };
        println!("{}{}  {text}{place}", name.blue().bold(), padding(name, width));
        if args.verbose {
            let line = match expand(saved, Vec::new(), Vec::new()) {
                Ok(line) => format!("$ {}", gitter_line(&line)),
                Err(problem) => format!("{}{}", *ERROR, show_controls(&problem)),
            };
            println!("{}  {line}", " ".repeat(width));
        }
    }
}

/// Lists the mistakes in both files, and exits with status 1 if there are any.
fn check() {
    let mut count = 0;
    for (path, problems) in config::check(&command_without_config(), check_saved) {
        let shown = path.display();
        match problems.as_deref() {
            None => println!("{shown}: {}", "not there".dimmed()),
            Some([]) => println!("{shown}: {}", "ok".green()),
            Some(problems) => {
                let word = if problems.len() == 1 { "mistake" } else { "mistakes" };
                println!("{shown}: {}", format!("{} {word}", problems.len()).red());
                for problem in problems {
                    // The file can come from someone else, and must not hide or fake a mistake.
                    let problem = show_controls(problem);
                    // Some show the line of the file below them.
                    println!("  {}", problem.trim_end().replace('\n', "\n    "));
                }
                count += problems.len();
            }
        }
    }
    if count > 0 {
        std::process::exit(1);
    }
}

fn create(local: bool, dry_run: bool) {
    let (path, content) = if local {
        (PathBuf::from(LOCAL_PATH), config::local_example())
    } else {
        let path = config::path().unwrap_or_else(|| fail("there is no home directory to use"));
        (path, config::global_example())
    };
    let shown = path.display();
    // Also a link that leads nowhere.
    if fs::symlink_metadata(&path).is_ok() {
        fail(&format!("{shown} already exists{}", tip("open it in an editor to change it")));
    }
    if dry_run {
        println!("{}", content.trim_end());
        eprintln!("Would create {shown} (dry run, nothing changed)");
        return;
    }
    if let Err(e) = write_new(&path, &content) {
        fail(&format!("cannot create {shown}: {}", reason(&e)));
    }
    println!("Created {shown}");
}

/// Fails if the file is there, even if it was created in the meantime.
fn write_new(path: &Path, content: &str) -> std::io::Result<()> {
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory).map_err(|e| match e.kind() {
            ErrorKind::AlreadyExists => ErrorKind::NotADirectory.into(),
            _ => e,
        })?;
    }
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?
        .write_all(content.as_bytes())
}

fn fail(problem: &str) -> ! {
    print_error!("{problem}");
    std::process::exit(1);
}
