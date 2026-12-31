//! The files that `gitter run --init` creates.

/// What `gitter run --init` writes. A test checks that its defaults are the ones of the command line.
pub fn global_example() -> String {
    include_str!("../../assets/config/global.toml").to_string()
}

/// What `gitter run --init --local` writes. Its defaults are the usual ones, but
/// they come before those of the user.
pub fn local_example() -> String {
    include_str!("../../assets/config/local.toml").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::{command_without_config, savable_options};
    use crate::config::Config;
    use crate::config::defaults::{COMMAND_DEFAULTS, DEFAULTS, as_text, take_command_defaults};
    use toml::Value;

    #[test]
    fn the_global_example_has_the_usual_defaults() {
        check_usual_defaults(&global_example());
    }

    #[test]
    fn the_local_example_has_the_usual_defaults() {
        check_usual_defaults(&local_example());
    }

    /// Each setting is there, or a comment names it, if setting it would change something.
    #[test]
    fn the_examples_name_all_settings() {
        let words = |text: &str| -> Vec<String> {
            let is_part = |c: char| c.is_ascii_alphanumeric() || c == '-';
            text.split(|c| !is_part(c)).map(String::from).collect()
        };
        for (example, is_local) in [(global_example(), false), (local_example(), true)] {
            for (command, options) in COMMAND_DEFAULTS {
                if is_local && command == "meta" {
                    continue; // `file` does not work there.
                }
                let header = format!("\n[defaults.{}]\n", command.replace(' ', "."));
                let (_, section) = example.split_once(&header).expect(command);
                let section = words(section.split("\n\n").next().unwrap());
                for option in options {
                    assert!(section.iter().any(|word| word == option), "{option} of {command}");
                }
            }
            let (_, display) = example.split_once("\n[display]\n").unwrap();
            assert!(words(display.split("\n\n").next().unwrap()).contains(&"unicode".into()));
            let (_, saved) = example.split_once("\n# Saved commands.").unwrap();
            let saved = words(saved.split("\n\n").next().unwrap());
            for option in [savable_options(false), savable_options(true)].concat() {
                assert!(saved.contains(&option), "{option} of saved commands");
            }
        }
    }

    fn check_usual_defaults(example: &str) {
        let mut example: Config = toml::from_str(example).unwrap();
        assert!(example.allows_unicode());
        let root = command_without_config();
        let mut problems = Vec::new();
        let commands = take_command_defaults(&root, &mut example.defaults, &mut problems);
        assert!(problems.is_empty(), "{problems:?}");
        // The flags are off, and the numbers of jobs are the ones in `validate`, `find/fetch.rs` and
        // `meta sync`.
        for (command, defaults) in &commands {
            for (name, value) in defaults {
                let usual = match (command.as_str(), name.as_str()) {
                    ("git" | "exec" | "script", "jobs") => Value::Integer(1),
                    ("list" | "tidy" | "meta status", "jobs") => Value::Integer(8),
                    ("meta sync", "jobs") => Value::Integer(4),
                    ("meta", "file") => Value::from(crate::META_FILE),
                    _ => Value::Boolean(false),
                };
                assert_eq!(value, &usual, "{name} of {command} in assets/config");
            }
        }
        let names: Vec<&str> = example.defaults.keys().map(String::as_str).collect();
        let mut expected = DEFAULTS.to_vec();
        expected.sort_unstable();
        assert_eq!(names, expected);

        for (name, value) in &example.defaults {
            let option = root.get_arguments().find(|arg| arg.get_long() == Some(name)).unwrap();
            let usual = option.get_default_values()[0].to_str().unwrap();
            assert_eq!(as_text(value).as_deref(), Some(usual), "{name} in assets/config");
        }
    }
}
