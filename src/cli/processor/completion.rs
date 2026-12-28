use crate::cli::gitter::{Completion, CompletionArgs, Shell, command, resolve_shell};
use crate::config;
use clap::{Arg, Command, value_parser};

/// Offers the saved commands, for zsh. It asks the program that was typed, which may be another
/// version than the `gitter` in the PATH.
const ZSH_SAVED: &str = r#"
_gitter_saved() {
    local line name
    local -a saved
    for line in "${(@f)$("$gitter_program" completion saved 2>/dev/null)}"; do
        [[ -n $line ]] || continue
        name=${line%%$'\t'*}
        saved+=("${${name//\\/\\\\}//:/\\:}:${line#*$'\t'}")
    done
    _describe -t saved 'saved command' saved
}

_gitter() {
    local gitter_program=${${(Q)words[1]}/#\~\//$HOME/}
"#;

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
    if shell == Shell::Zsh {
        script = with_saved(&script);
    }
    print!("{script}");
}

/// One line for each saved command: its name, a tab, and what it does.
fn saved() {
    let Ok(config) = config::config() else { return };
    for (name, saved) in &config.commands {
        // The file can come from someone else, and this goes to the terminal.
        if name.contains(char::is_control) {
            continue;
        }
        let about = saved.about.clone().unwrap_or_else(|| saved.run.join(" "));
        println!("{name}\t{}", about.replace(char::is_control, " "));
    }
}

/// The script for zsh, which offers the saved commands after `gitter run`.
fn with_saved(script: &str) -> String {
    let mut text = String::new();
    for line in script.lines() {
        if line == "_gitter() {" {
            text += ZSH_SAVED.trim_start();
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
