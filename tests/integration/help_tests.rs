#[test]
fn help_displays_command_usage() {
    gitter_test_partial!(
        args: { "help" }
        stdout: {
            "Usage: gitter [OPTIONS] <COMMAND>",
            "gitter [OPTIONS] <GIT_ARGS>...",
            "Commands:",
            "list", "[aliases: ls, l]",
            "git", "[alias: g]",
            "exec", "[alias: e]",
            "script", "[alias: s]",
            "bash", "[alias: b]",
            "completion",
            "help", "Explain a command or a topic",
            "meta",
            "Arguments:",
            "<GIT_ARGS>...",
            "Options:",
            "-h, --help",
            "-V, --version",
        }
        stderr: { }
    );
}

#[test]
fn help_lists_available_placeholders() {
    gitter_test_partial!(
        args: { "help", "placeholders" }
        stdout: {
            "{_remote:n_}",
            "{_remote:f_}",
            "{_remote:p_}",
            "{_name_}",
            "{_path:r_}",
            "{_path:a_}",
            "{_nesting_}",
            "{_branch:n_}",
            "{_branch:c_}",
            "{_hash:f_}",
            "{_hash:<n>_}",
            "{_commit:c_}",
            "{_author:e_}",
            "{_author:n_}",
            "{_time:r_}",
            "{_time:rc_}",
            "{_time:a_}",
            "{_dirty_}",
            "{_bare_}",
            "{_size_}",
            "{_language_}",
        }
        stderr: { }
    );
}

#[test]
fn help_describes_gitterignore_patterns() {
    gitter_test_partial!(
        args: { "help", "gitterignore" }
        stdout: {
            "Gitterignore File Format",
            "path/to/repo",
            "prefix*",
            "dir_name/*",
            "dir/**/name",
            "!pattern",
        }
        stderr: { }
    );
}

#[test]
fn help_describes_filter_syntax() {
    gitter_test_partial!(
        args: { "help", "filters" }
        stdout: {
            "Description:",
            "General Syntax:",
            "<filter_clause> && <filter_clause>",
            "<filter_clause> || <filter_clause>",
            "! <filter_clause>",
            "(<expression>)",
            "Filter Clause Format:",
            "[!] <prefix>:<value_pattern>",
            "Prefixes:",
            "path",
            "name",
            "branch",
            "dirty",
            "bare",
            "language",
            "active",
            "Value Patterns:",
            "value",
            "value+",
            "+value",
            "+value+",
            "Active Filter Value Patterns:",
            "Duration units:",
            "y (years)",
            "mo (months)",
            "d (days)",
            "h (hours)",
            "mi (minutes)",
            "s (seconds).",
            "<duration",
            ">duration",
            "duration",
            "Examples:",
            "Matches repositories",
        }
        stderr: { }
    );
}

#[test]
fn help_documents_shell_completion_setup() {
    gitter_test_partial!(
        args: { "help", "completions" }
        stdout: {
            "Quick Setup Commands",
            "gitter completion bash",
            "gitter completion zsh",
            "gitter completion fish",
            "eval (gitter completion elvish | slurp)",
            "gitter completion powershell | Out-String | Invoke-Expression",
        }
        stderr: { }
    );
}

mod commands {
    use assert_cmd::prelude::*;
    use std::process::Command;

    fn gitter(args: &[&str]) -> (Option<i32>, String, String) {
        let output = Command::cargo_bin("gitter")
            .unwrap()
            .args(args)
            // Nothing to find, in case a command runs instead of being explained.
            .current_dir(std::env::temp_dir().canonicalize().unwrap())
            .env_remove("CLICOLOR_FORCE")
            .output()
            .unwrap();
        (
            output.status.code(),
            String::from_utf8(output.stdout).unwrap(),
            String::from_utf8(output.stderr).unwrap(),
        )
    }

    /// The common options in the help of a command.
    fn common_options(help: &str) -> Vec<&str> {
        let common = help.split_once("Common Options:").map_or("", |(_, common)| common);
        let names = common.lines().filter_map(|line| line.trim_start().split("--").nth(1));
        names.filter_map(|name| name.split(' ').next()).collect()
    }

    #[test]
    fn help_leaves_out_common_options_without_effect() {
        let find = [
            "pwd",
            "max-depth",
            "info-template",
            "filter",
            "failed",
            "worktrees",
            "align",
            "sort",
            "reverse",
        ];
        let print = ["show-command", "show-info", "quiet"];
        let run = [&find[..], &print, &["color", "no-defaults"]].concat();
        let status =
            ["pwd", "max-depth", "filter", "align", "sort", "reverse", "color", "no-defaults"];
        let recorded = ["pwd", "filter", "align", "color", "no-defaults"];
        for (command, expected) in [
            (&["git"][..], &run[..]),
            (&["exec"], &run),
            (&["bash"], &run),
            (&["script"], &run),
            (&["run"], &run),
            (&["list"], &[&find[..], &["color", "no-defaults"]].concat()),
            (
                &["tidy"],
                &[
                    "pwd",
                    "max-depth",
                    "filter",
                    "failed",
                    "align",
                    "sort",
                    "reverse",
                    "color",
                    "no-defaults",
                ],
            ),
            (&["meta"], &status),
            (&["meta", "status"], &status),
            (&["meta", "dump"], &status),
            (&["meta", "sync"], &recorded),
            (&["meta", "list"], &recorded),
            (&["meta", "add"], &["pwd", "align", "color", "no-defaults"]),
            (&["meta", "remove"], &["pwd", "align", "color", "no-defaults"]),
            (&["meta", "init"], &["pwd", "color", "no-defaults"]),
            (&["help"], &["color"]),
            (&["completion"], &[]),
            (&["man"], &["pwd", "color"]),
        ] {
            // Each way to ask gives the help, and does not run the command.
            let (status, help, err) = gitter(&[command, &["-h"]].concat());
            assert_eq!((status, err.as_str()), (Some(0), ""), "{command:?}");
            let usage = format!("\nUsage: gitter {} ", command.join(" "));
            assert!(help.contains(&usage), "{help}");
            assert_eq!(common_options(&help), expected, "{command:?}");
            // The full help is the same with `gitter help`.
            let full = gitter(&[command, &["--help"]].concat());
            assert_eq!(full.0, Some(0), "{command:?}");
            assert!(full.1.contains(&usage), "{}", full.1);
            assert_eq!(gitter(&[&["help"], command].concat()), full, "{command:?}");
        }
    }

    #[test]
    fn details_are_only_in_the_full_help() {
        for command in [&["list"][..], &["exec"], &[]] {
            let (_, short, _) = gitter(&[command, &["-h"]].concat());
            let (_, full, _) = gitter(&[command, &["--help"]].concat());
            for detail in ["{_repo_}  {_dirty_}", "`gitter help config`", "`auto`"] {
                assert!(!short.contains(detail), "{detail}: {short}");
                assert!(full.contains(detail), "{detail}: {full}");
            }
            // The template of the program, on one line or not.
            let words = full.split_whitespace().collect::<Vec<_>>().join(" ");
            let template = "[default: \"{_repo_} {_dirty_} {_branch:n_} {_hash:8_} {_time:r_} \
                            {_author:n_}\"]";
            assert!(words.contains(template), "{full}");
        }
    }

    #[test]
    fn nothing_follows_a_topic() {
        for topic in ["placeholders", "gitterignore", "filters", "completions", "config"] {
            let (status, out, err) = gitter(&["help", topic, "sync"]);
            assert_eq!((status, out.as_str()), (Some(2), ""), "{topic}");
            let expected = format!("error: `{topic}` is a topic, and `sync` cannot follow it\n");
            assert!(err.starts_with(&expected), "{err}");
        }
    }

    #[test]
    fn options_without_effect_are_errors() {
        let output = [&["-q"][..], &["-c", "never"], &["-i", "never"]];
        let template = [&["-t", "x"][..]];
        let search = [&["-d1"][..], &["-s", "name"], &["-r"]];
        let filter = [&["-f", "name:x"][..]];
        let align = [&["-a", "never"][..]];
        let long = |option: &[&str]| match option[0] {
            "-q" => "quiet",
            "-c" => "show-command",
            "-i" => "show-info",
            "-t" => "info-template",
            "-d1" => "max-depth",
            "-s" => "sort",
            "-r" => "reverse",
            "-f" => "filter",
            _ => "align",
        };
        let printed = [&output[..], &template].concat();
        let recorded = [&printed[..], &search].concat();
        let named = [&recorded[..], &filter].concat();
        let all = [&named[..], &align].concat();
        for (command, name, unused) in [
            (&["ls"][..], "list", &output[..]),
            (&["meta"], "meta", &printed),
            (&["meta", "status"], "meta status", &printed),
            (&["meta", "dump", "-n"], "meta dump", &printed),
            (&["meta", "sync", "-n"], "meta sync", &recorded),
            (&["meta", "ls"], "meta list", &recorded),
            (&["meta", "rm", "-n", "x"], "meta remove", &named),
            (&["meta", "add", "-n", "x"], "meta add", &named),
            (&["meta", "init", "-n"], "meta init", &all),
            (&["completion", "bash"], "completion", &all),
            (&["man"], "man", &all),
            (&["help", "filters"], "help", &all),
        ] {
            for option in unused {
                let expected = format!(
                    "error: `gitter {name}` does not use --{}\n  tip: see `gitter help {name}`\n",
                    long(option)
                );
                let expected = (Some(2), String::new(), expected);
                assert_eq!(gitter(&[command, option].concat()), expected, "{command:?}");
                assert_eq!(gitter(&[option, command].concat()), expected, "{command:?}");
            }
            // These change nothing by mistake.
            for harmless in [&["--color", "never"][..], &["-C", "."]] {
                let (status, _, err) = gitter(&[harmless, command].concat());
                assert_ne!(status, Some(2), "{command:?} {harmless:?}: {err}");
            }
        }
    }

    #[test]
    fn help_accepts_aliases_and_rejects_other_words() {
        for (alias, name) in [("ls", "list"), ("l", "list"), ("g", "git"), ("e", "exec")] {
            assert_eq!(gitter(&["help", alias]), gitter(&["help", name]), "{alias}");
        }
        assert_eq!(gitter(&["help", "meta", "rm"]), gitter(&["help", "meta", "remove"]));

        for (args, error) in [
            (&["help", "lst"][..], "error: invalid value 'lst' for '[TOPIC]'"),
            (&["help", "meta", "snyc"], "error: `gitter meta` has no command `snyc`"),
            (&["help", "list", "x"], "error: `gitter list` has no command `x`"),
        ] {
            let (status, out, err) = gitter(args);
            assert_eq!((status, out.as_str()), (Some(2), ""), "{args:?}");
            assert!(err.starts_with(error), "{err}");
        }
        assert!(gitter(&["help", "lst"]).2.contains("tip: a similar value exists: 'list'"));
        // `completions` is the topic, and `completion` the command.
        assert!(gitter(&["help", "completions"]).1.contains("Quick Setup Commands"));
        // That script only works at the top of a file, so this would break a profile.
        assert!(!gitter(&["help", "completions"]).1.contains(">> $PROFILE"));
        assert!(gitter(&["help", "completion"]).1.contains("Usage: gitter completion"));
    }
}
