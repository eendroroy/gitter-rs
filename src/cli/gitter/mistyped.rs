use super::command;
use crate::print_error;
use crate::style::tip;
use clap::{Arg, Command};
use std::process;

/// Without a command of gitter, everything goes to git, also what was meant for gitter. Exits with
/// a tip then, instead of failing in every repository. `gitter git …` and `gitter -- …` never do.
pub fn reject_mistyped(git_args: &[String]) {
    let separator = std::env::args_os().rev().nth(git_args.len());
    if separator.is_some_and(|arg| arg == "--") {
        return;
    }
    let Some(first) = git_args.first() else { return };
    let problem = match first.strip_prefix("--") {
        Some(option) => mistyped_option(option.split('=').next().unwrap_or(option)),
        None => mistyped_command(first),
    };
    if let Some((problem, advice)) = problem {
        print_error!("{problem}{}", tip(&advice));
        process::exit(2);
    }
}

fn mistyped_command(word: &str) -> Option<(String, String)> {
    let gitter = command();
    let name = similar(word, gitter.get_subcommands().map(Command::get_name))?;
    if is_git_command(word) {
        return None;
    }
    let problem = format!("`{word}` is not a command of gitter or git");
    let advice =
        format!("did you mean `gitter {name}`? `gitter git {word}` passes it to git anyway");
    Some((problem, advice))
}

fn mistyped_option(name: &str) -> Option<(String, String)> {
    let gitter = command();
    if let Some(path) = command_with(&gitter, name) {
        let problem = format!("--{name} does not go before the command");
        return Some((problem, format!("write it after the command: `gitter {path} --{name}`")));
    }
    let option = similar(name, gitter.get_arguments().filter_map(Arg::get_long))?;
    let advice = format!("a similar option exists: `--{option}`");
    Some((format!("unknown option --{name}"), advice))
}

/// The first command that has an option with this name, such as `meta sync`. The common options are
/// not looked for, as they do go before the command.
fn command_with(parent: &Command, option: &str) -> Option<String> {
    parent.get_subcommands().find_map(|command| {
        let mut options = command.get_arguments().filter(|arg| !arg.is_hide_set());
        if options.any(|arg| arg.get_long() == Some(option)) {
            return Some(command.get_name().to_string());
        }
        Some(format!("{} {}", command.get_name(), command_with(command, option)?))
    })
}

/// Whether git has a command or an alias with this name; also if git cannot tell.
fn is_git_command(word: &str) -> bool {
    let list = process::Command::new("git").arg("--list-cmds=main,others,alias").output();
    match list {
        Ok(list) if list.status.success() => {
            String::from_utf8_lossy(&list.stdout).lines().any(|name| name == word)
        }
        _ => true,
    }
}

/// The name that is a typing mistake or two away from `word`.
fn similar<'a>(word: &str, names: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let length = word.chars().count();
    if length < 3 {
        return None;
    }
    let limit = if length < 5 { 1 } else { 2 };
    names
        .map(|name| (distance(word, name), name))
        .filter(|(distance, _)| *distance <= limit)
        .min()
        .map(|(_, name)| name)
}

/// How many letters are added, left out, replaced or swapped with the next one.
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<_>, Vec<_>) = (a.chars().collect(), b.chars().collect());
    let mut rows = vec![(0..=b.len()).collect::<Vec<_>>()];
    for i in 1..=a.len() {
        let mut row = vec![i];
        for j in 1..=b.len() {
            let replaced = rows[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]);
            let mut least = replaced.min(rows[i - 1][j] + 1).min(row[j - 1] + 1);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                least = least.min(rows[i - 2][j - 2] + 1);
            }
            row.push(least);
        }
        rows.push(row);
    }
    rows[a.len()][b.len()]
}

#[cfg(test)]
mod tests {
    use super::{distance, similar};

    #[test]
    fn distances_count_typing_mistakes() {
        for (a, b, expected) in [
            ("list", "list", 0),
            ("lst", "list", 1),
            ("lisst", "list", 1),
            ("lits", "list", 1),
            ("dryrun", "dry-run", 1),
            ("bsh", "exec", 4),
            ("", "git", 3),
        ] {
            assert_eq!(distance(a, b), expected, "{a} {b}");
            assert_eq!(distance(b, a), expected, "{b} {a}");
        }
    }

    #[test]
    fn short_words_allow_one_mistake() {
        let names = ["list", "script", "meta"];
        for (word, expected) in [
            ("lst", Some("list")),
            ("sript", Some("script")),
            ("scirtp", Some("script")),
            ("mt", None),
            ("mets", Some("meta")),
            ("mute", None),
            ("status", None),
        ] {
            assert_eq!(similar(word, names.into_iter()), expected, "{word}");
        }
    }
}
