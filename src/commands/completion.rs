use crate::cli::args::{Completion, CompletionArgs, Shell, resolve_shell};
use crate::cli::{command, config};
use crate::macros::cannot_print;
use crate::println;
use clap::{Arg, Command, value_parser};
use std::io::{self, Write};

pub fn completion(args: &CompletionArgs) {
    let shell = match args.shell {
        Some(Completion::Saved) => return saved(),
        Some(Completion::Script(shell)) => Some(shell),
        None => None,
    };
    let shell = resolve_shell(shell);
    // Not all scripts leave out hidden values, such as `saved`.
    let shells = |arg: Arg| match arg.get_id().as_str() {
        "shell" => arg.value_parser(value_parser!(Shell)),
        _ => arg,
    };
    let mut command = command().mut_subcommands(|command| match command.get_name() {
        "completion" => command.mut_args(shells),
        _ => command,
    });
    if shell == Shell::Zsh {
        command = without_git_args(&command);
    }
    let mut script = Vec::new();
    clap_complete::generate(shell, &mut command, "gitter", &mut script);
    let mut script = String::from_utf8(script).expect("a completion script is text");
    if shell == Shell::Fish {
        script += &fish_arguments(&command);
    }
    script = with_saved(shell, script, &command);
    // Not with `print!`, which would take out escape codes that belong to the script.
    io::stdout().write_all(script.as_bytes()).unwrap_or_else(|e| cannot_print(&e));
}

/// One line for each saved command: its name, a tab, and what it does.
fn saved() {
    let Ok(config) = config() else { return };
    for (name, saved) in &config.commands {
        // The file can come from someone else, and this goes to the terminal. A name like an option
        // cannot be run.
        if name.contains(char::is_control) || name.starts_with('-') {
            continue;
        }
        let about = saved.about.clone().unwrap_or_else(|| saved.run.join(" "));
        println!("{name}\t{}", about.replace(char::is_control, " "));
    }
}

/// The script, which then offers the saved commands after `gitter run`.
fn with_saved(shell: Shell, script: String, root: &Command) -> String {
    match shell {
        Shell::Bash => {
            let options = value_options(root).join(" | ");
            let functions =
                include_str!("completion/saved.bash").replace("VALUE_OPTIONS", &options);
            let start = "        gitter__subcmd__run)\n";
            let call = format!("{start}            _gitter_saved \"$1\" && return 0\n");
            functions + &script.replacen(start, &call, 1)
        }
        Shell::Elvish => {
            let (function, start) = ("    var command = 'gitter'\n", "        &'gitter;run'= {\n");
            let saved = include_str!("completion/saved.elv").to_string() + function;
            script
                .replacen("use str;\n", "use str;\nuse os;\n", 1)
                .replacen(function, &saved, 1)
                .replacen(start, &format!("{start}            saved\n"), 1)
        }
        Shell::Fish => {
            let options = run_options(root).join(" ");
            script + &include_str!("completion/saved.fish").replace("RUN_OPTIONS", &options)
        }
        Shell::PowerShell => {
            let end = "    $completions.Where{";
            let saved = include_str!("completion/saved.ps1").to_string() + end;
            script.replacen(end, &saved, 1)
        }
        Shell::Zsh => zsh_with_saved(&script),
        _ => script,
    }
}

/// The options before or after `run` whose value can be the next word, for bash.
fn value_options(root: &Command) -> Vec<String> {
    let run = root.find_subcommand("run").into_iter().flat_map(Command::get_arguments);
    let mut names: Vec<String> = root
        .get_arguments()
        .chain(run)
        .filter(|arg| !arg.is_positional() && arg.get_action().takes_values())
        .flat_map(|arg| {
            let short = arg.get_short().map(|short| format!("-{short}"));
            short.into_iter().chain(arg.get_long().map(|long| format!("--{long}")))
        })
        .collect();
    names.sort();
    names.dedup();
    names
}

/// The options that only `run` has, as `argparse` of fish wants them.
fn run_options(root: &Command) -> Vec<String> {
    let is_common =
        |arg: &Arg| root.get_arguments().any(|other| other.get_long() == arg.get_long());
    let run = root.find_subcommand("run").into_iter().flat_map(Command::get_arguments);
    run.filter(|arg| !arg.is_positional() && !is_common(arg))
        .filter_map(|arg| {
            let short = arg.get_short().map(|short| format!("{short}/")).unwrap_or_default();
            let value = if arg.get_action().takes_values() { "=" } else { "" };
            Some(format!("{short}{}{value}", arg.get_long()?))
        })
        .collect()
}

fn zsh_with_saved(script: &str) -> String {
    let mut text = String::new();
    for line in script.lines() {
        if line == "_gitter() {" {
            text += include_str!("completion/saved.zsh");
            continue;
        }
        // These only count after `--`, and can be anything.
        if line.starts_with("'*::args -- More arguments for the end of the command") {
            continue;
        }
        text += line;
        if line.starts_with("'::name -- Name of the saved command") {
            // Between the colon and the quote goes what to offer.
            text.truncate(text.len() - "' \\".len());
            text += "_gitter_saved' \\";
        }
        text.push('\n');
    }
    text
}

/// The script for zsh would take the first word for `git_args`, and look for the command in the
/// second one. So after `gitter run`, it would only know the common options.
fn without_git_args(root: &Command) -> Command {
    let args = root.get_arguments().filter(|arg| arg.get_id() != "git_args");
    Command::new("gitter")
        .version(env!("CARGO_PKG_VERSION"))
        // They are among the arguments already, and `help` among the commands.
        .disable_help_flag(true)
        .disable_version_flag(true)
        .disable_help_subcommand(true)
        .args(args.cloned())
        .subcommands(root.get_subcommands().cloned())
}

/// The values of arguments such as the topic of `gitter help`, which clap leaves out for fish.
fn fish_arguments(root: &Command) -> String {
    let mut lines = String::new();
    for command in root.get_subcommands() {
        let values = command.get_positionals().next().map(|arg| arg.get_possible_values());
        let names: Vec<_> = values.iter().flatten().map(|value| value.get_name()).collect();
        if !names.is_empty() {
            lines += &format!(
                "complete -c gitter -n \"__fish_gitter_using_subcommand {}\" -f -a \"{}\"\n",
                command.get_name(),
                names.join(" ")
            );
        }
    }
    lines
}
