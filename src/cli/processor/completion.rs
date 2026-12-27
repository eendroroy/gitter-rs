use crate::cli::gitter::{CompletionArgs, Shell, command, resolve_shell};
use clap::Command;

pub fn completion(args: &CompletionArgs) {
    let shell = resolve_shell(args.shell);
    let mut command = command();
    let mut script = Vec::new();
    clap_complete::generate(shell, &mut command, "gitter", &mut script);
    let mut script = String::from_utf8(script).expect("a completion script is text");
    if shell == Shell::Fish {
        script += &fish_arguments(&command);
    }
    print!("{script}");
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
