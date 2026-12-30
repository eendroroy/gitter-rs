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
    use crate::cli::command_line::command_without_config;
    use crate::config::Config;
    use crate::config::defaults::{DEFAULTS, as_text, take_command_defaults};
    use toml::Value;

    #[test]
    fn the_global_example_has_the_usual_defaults() {
        check_usual_defaults(&global_example());
    }

    #[test]
    fn the_local_example_has_the_usual_defaults() {
        check_usual_defaults(&local_example());
    }

    fn check_usual_defaults(example: &str) {
        let mut example: Config = toml::from_str(example).unwrap();
        let root = command_without_config();
        let mut problems = Vec::new();
        let commands = take_command_defaults(&root, &mut example.defaults, &mut problems);
        assert!(problems.is_empty(), "{problems:?}");
        // The flags are off, and the numbers of jobs are the ones in `main` and `meta sync`.
        for (command, defaults) in &commands {
            for (name, value) in defaults {
                let usual = match (command.as_str(), name.as_str()) {
                    ("git", "jobs") => Value::Integer(1),
                    ("meta sync", "jobs") => Value::Integer(4),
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
