//! Deprecated commands. They are rewritten to the current ones before they are parsed, so that no
//! other part has to know them.

use super::attached_values::{Next, read};
use crate::print_warn;
use crate::style::tip;
use clap::Command;
use std::ffi::{OsStr, OsString};

/// All deprecated commands. To add one, add a line.
const ALIASES: [Alias; 1] = [Alias {
    names: &["bash", "b"],
    command: "exec",
    args: &["bash", "-c"],
    rest: Rest::Joined("<CODE>"),
}];

/// `gitter <NAME> [OPTIONS] <REST>` stands for `gitter <COMMAND> [OPTIONS] <ARGS> <REST>`.
pub struct Alias {
    /// The first one is for the warning.
    names: &'static [&'static str],
    pub command: &'static str,
    args: &'static [&'static str],
    rest: Rest,
}

/// What follows the options, with its name for the warning.
enum Rest {
    /// All words are one argument, with spaces between them.
    Joined(&'static str),
    /// Each word stays an argument.
    #[cfg_attr(not(test), expect(dead_code, reason = "no deprecated command needs it yet"))]
    Separate(&'static str),
}

impl Alias {
    pub fn warn(&self) {
        let rest = match self.rest {
            Rest::Joined(name) => format!("'{name}'"),
            Rest::Separate(name) => name.to_string(),
        };
        let current = [&[self.command], self.args, &[&rest]].concat().join(" ");
        let tip = tip(&format!("use `gitter {current}`"));
        print_warn!("`gitter {}` is deprecated{tip}", self.names[0]);
    }

    /// Rewrites `args`, which have the name of this alias at `at`.
    fn apply(&self, root: &Command, args: &mut Vec<OsString>, at: usize) {
        args[at] = self.command.into();
        if self.args.is_empty() {
            return; // Only the name is another one.
        }
        let command = root.find_subcommand(self.command).expect("a command of gitter");
        let start = skip_options(command, args, at + 1);
        let is_escaped = args.get(start).is_some_and(|word| word == "--");
        let rest = args.get(start + usize::from(is_escaped)..).unwrap_or_default().to_vec();
        let is_option = |word: &OsString| !is_escaped && word.to_string_lossy().starts_with('-');
        // Then clap reports that something is missing, or a mistyped option.
        if rest.first().is_none_or(is_option) {
            return;
        }
        args.truncate(start);
        args.extend(self.args.iter().map(OsString::from));
        match self.rest {
            Rest::Joined(_) => args.push(rest.join(OsStr::new(" "))),
            Rest::Separate(_) => args.extend(rest),
        }
    }
}

/// The deprecated command with this name.
pub fn alias(name: &OsStr) -> Option<&'static Alias> {
    ALIASES.iter().find(|alias| alias.names.iter().any(|other| name == *other))
}

/// Rewrites a deprecated command in `args`, also after `help`, and returns it. `root` knows the options around it.
pub fn rewrite(root: &Command, args: &mut Vec<OsString>) -> Option<&'static Alias> {
    let at = skip_options(root, args, 1);
    let name = args.get(at)?;
    if name == "help" {
        let help = root.find_subcommand(name).expect("a command of gitter");
        let topic = skip_options(help, args, at + 1);
        let alias = alias(args.get(topic)?)?;
        args[topic] = alias.command.into();
        return Some(alias);
    }
    let alias = alias(name)?;
    alias.apply(root, args, at);
    Some(alias)
}

/// The index of the first argument from `index` on that is no option of `command` or its value.
fn skip_options(command: &Command, args: &[OsString], mut index: usize) -> usize {
    while let Some(text) = args.get(index).and_then(|arg| arg.to_str()) {
        index += match read(command, text) {
            Next::Option | Next::Expanded(_) => 1,
            Next::OptionAndValue(_) => 2,
            Next::Subcommand(_) | Next::Rest => break,
        };
    }
    index
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::command_without_config;

    fn applied(alias: &Alias, line: &str) -> String {
        let mut args: Vec<OsString> = line.split(' ').map(OsString::from).collect();
        let root = command_without_config();
        let at = skip_options(&root, &args, 1);
        alias.apply(&root, &mut args, at);
        args.join(OsStr::new("|")).into_string().unwrap()
    }

    #[test]
    fn each_alias_stands_for_a_command_and_hides_none() {
        let root = command_without_config();
        for alias in &ALIASES {
            assert!(root.find_subcommand(alias.command).is_some(), "{}", alias.command);
            for name in alias.names {
                assert!(root.find_subcommand(name).is_none(), "{name} is a command");
            }
        }
    }

    #[test]
    fn aliases_can_join_the_rest_keep_it_or_only_have_another_name() {
        let alias = |args, rest| Alias {
            names: &["old"],
            command: "exec",
            args,
            rest,
        };
        let joined = alias(&["sh", "-c"], Rest::Joined("<CODE>"));
        assert_eq!(applied(&joined, "gitter -d 3 old -j2 a -b"), "gitter|-d|3|exec|-j2|sh|-c|a -b");
        assert_eq!(applied(&joined, "gitter old -- -a b"), "gitter|exec|sh|-c|-a b");
        assert_eq!(applied(&joined, "gitter old --nope a"), "gitter|exec|--nope|a");
        let separate = alias(&["cargo"], Rest::Separate("<ARGS>"));
        assert_eq!(applied(&separate, "gitter old -n a -b"), "gitter|exec|-n|cargo|a|-b");
        let renamed = alias(&[], Rest::Separate("<PROGRAM>"));
        assert_eq!(applied(&renamed, "gitter old -- a -b"), "gitter|exec|--|a|-b");
    }
}
