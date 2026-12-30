use crate::STYLE;
use crate::cli::command_line::{
    RunArgs, check_saved, command_without_config, config as current_config, expand,
};
use crate::config::{self, LOCAL_PATH};
use crate::contract::{Outcome, Stop};
use crate::style::{
    ERROR, command_line, display_width, gitter_line, one_line, padding, reason, show_controls, tip,
};
use crate::{eprintln, println};
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

/// Lists the saved commands, or creates or checks a configuration file. With a name, `parse_args` has already
/// put in what it stands for.
pub fn run(args: &RunArgs, dry_run: bool) -> Result<Outcome, Stop> {
    if args.init {
        return create(args.local, dry_run);
    }
    if args.check {
        return Ok(check());
    }
    // A mistake in a file was reported before.
    let Ok(config) = current_config() else {
        return Ok(Outcome::Good);
    };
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
        return Ok(Outcome::Good);
    }
    // A name or text on more than one line could look like another command, or like what this one runs.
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
            STYLE.note.apply(&format!("  ({LOCAL_PATH})"))
        } else {
            String::new()
        };
        println!("{}{}  {text}{place}", STYLE.saved_command.apply(name), padding(name, width));
        if args.verbose {
            let line = match expand(saved, Vec::new(), Vec::new()) {
                Ok(line) => format!("$ {}", gitter_line(&line)),
                Err(problem) => format!("{}{}", *ERROR, show_controls(&problem)),
            };
            println!("{}  {line}", " ".repeat(width));
        }
    }
    Ok(Outcome::Good)
}

/// Lists the mistakes in both files.
fn check() -> Outcome {
    let mut count = 0;
    for (path, problems) in config::check(&command_without_config(), check_saved) {
        let shown = path.display();
        match problems.as_deref() {
            None => println!("{shown}: {}", STYLE.missing.apply("not there")),
            Some([]) => println!("{shown}: {}", STYLE.good.apply("ok")),
            Some(problems) => {
                let word = if problems.len() == 1 { "mistake" } else { "mistakes" };
                println!("{shown}: {}", STYLE.bad.apply(&format!("{} {word}", problems.len())));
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
    Outcome::of(count > 0)
}

fn create(local: bool, dry_run: bool) -> Result<Outcome, Stop> {
    let (path, content) = if local {
        (PathBuf::from(LOCAL_PATH), config::local_example())
    } else {
        let path = config::path();
        let path = path.ok_or_else(|| Stop::failed("there is no home directory to use"))?;
        (path, config::global_example())
    };
    let shown = path.display();
    // Also a link that leads nowhere.
    if fs::symlink_metadata(&path).is_ok() {
        let tip = tip("open it in an editor to change it");
        return Err(Stop::failed(format!("{shown} already exists{tip}")));
    }
    if dry_run {
        println!("{}", content.trim_end());
        eprintln!("Would create {shown} (dry run, nothing changed)");
        return Ok(Outcome::Good);
    }
    write_new(&path, &content)
        .map_err(|e| Stop::failed(format!("cannot create {shown}: {}", reason(&e))))?;
    println!("Created {shown}");
    Ok(Outcome::Good)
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
