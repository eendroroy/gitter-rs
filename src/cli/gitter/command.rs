use super::Gitter;
use crate::config::{self, Config};
use clap::{Command, CommandFactory};

const SEARCH: [&str; 1] = ["max_depth"];
const ORDER: [&str; 2] = ["sort", "reverse"];
const OUTPUT: [&str; 4] = ["info_template", "show_command", "show_info", "quiet"];

/// The command line. Unlike `Gitter::command`, the help of a command leaves out the common options
/// that it does not use, and `reject_unused` stops if one of them is given.
pub fn command() -> Command {
    build(true)
}

/// The command line without the defaults from the configuration files. An invalid one must not stop
/// a command that has no use for it, such as `completion` when a shell starts.
pub fn command_without_config() -> Command {
    build(false)
}

/// The configuration, or a message about a mistake in it.
pub fn config() -> Result<&'static Config, &'static str> {
    config::config(command_without_config)
}

fn build(with_config: bool) -> Command {
    let mut root = Gitter::command();
    let config = if with_config { config().ok() } else { None };
    root = root.mut_args(|arg| {
        match config.zip(arg.get_long()).and_then(|(config, long)| config.default_for(long)) {
            Some(value) => arg.default_value(value),
            None => arg,
        }
    });

    hide(&mut root, &["list"], &[&OUTPUT[1..]]);
    for path in [&["tidy"][..], &["meta"], &["meta", "status"], &["meta", "dump"]] {
        hide(&mut root, path, &[&OUTPUT]);
    }
    for path in [&["meta", "sync"], &["meta", "list"], &["meta", "label"], &["meta", "unlabel"]] {
        hide(&mut root, path, &[&SEARCH, &ORDER, &OUTPUT]);
    }
    for path in [&["meta", "add"], &["meta", "remove"]] {
        hide(&mut root, path, &[&SEARCH, &ORDER, &OUTPUT, &["filter"]]);
    }
    for path in [&["meta", "init"][..], &["help"], &["completion"], &["man"]] {
        hide(&mut root, path, &[&SEARCH, &ORDER, &OUTPUT, &["filter", "align"]]);
    }
    hide(&mut root, &["help"], &[&["directory"]]);
    hide(&mut root, &["completion"], &[&["directory", "color"]]);
    for path in ["help", "completion", "man"] {
        hide(&mut root, &[path], &[&["no_defaults"]]);
    }

    let meta = root.find_subcommand("meta").expect("a command of gitter");
    let names: Vec<_> = meta.get_subcommands().map(|c| c.get_name().to_string()).collect();
    for path in [&["meta"][..], &["help"], &["completion"], &["man"]] {
        hide(&mut root, path, &[&["failed", "worktrees"]]);
    }
    for name in &names {
        hide(&mut root, &["meta", name], &[&["failed", "worktrees"]]);
    }

    // The branches of a linked worktree are those of its main repository.
    hide(&mut root, &["tidy"], &[&["worktrees"]]);

    root.build(); // gives the commands the other common options
    root
}

/// Gives the command at `path` hidden versions of common options, which clap then leaves alone. This
/// must come before `build`, after which a change would mix up the options.
fn hide(root: &mut Command, path: &[&str], options: &[&[&str]]) {
    let hidden: Vec<_> = root
        .get_arguments()
        .filter(|arg| options.iter().copied().flatten().any(|id| arg.get_id() == id))
        .map(|arg| arg.clone().hide(true))
        .collect();
    let command = path.iter().fold(root, |command, name| {
        command.find_subcommand_mut(name).expect("a command of gitter")
    });
    let new = hidden
        .into_iter()
        .filter(|arg| command.get_arguments().all(|a| a.get_id() != arg.get_id()));
    let new: Vec<_> = new.collect();
    *command = std::mem::take(command).args(new);
}
