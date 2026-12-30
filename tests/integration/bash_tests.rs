//! Shell code with `gitter exec bash -c`, and `gitter bash`, its deprecated form.

use crate::support::{Outcome, gitter_command, outcome, temp_dir};
use std::fs;
use std::path::Path;
use std::process::Command;

const DEPRECATED: &str = "\
warning: `gitter bash` is deprecated
  tip: use `gitter exec bash -c '<CODE>'`
";

fn gitter(root: &Path, args: &[&str]) -> Outcome {
    outcome(gitter_command(root).env("XDG_CONFIG_HOME", root.join("config")).args(args))
}

#[test]
fn bash_runs_echo_with_repository_placeholders() {
    gitter_test!(
        args:  {"exec", "-d", "3", "-i", "never", "-c", "never", "-f", "path:.local+", "bash", "-c", "echo  {_name_} {_commit:c_}"}
        stdout: {
            "repo_00 1",
            "repo_02 1",
            "repo_03 1",
            "repo_04 1",
            "repo_05 1",
            "repo_06 1",
            "repo_07 0",
            "repo_bare_00 1",
            "repo_bare_06 1",
            "repo_11 1",
        }
        stderr: {}
    );
}

#[test]
fn bash_displays_commands_and_their_output() {
    gitter_test!(
        args:  {"exec", "-d", "3", "-i", "never", "-f", "path:.local+", "bash", "-c", "echo {_name_} {_commit:c_}"}
        stdout: {
            r"\$ bash -c 'echo repo_00 1'",
            "repo_00 1",
            "^$",
            r"\$ bash -c 'echo repo_02 1'",
            "repo_02 1",
            "^$",
            r"\$ bash -c 'echo repo_03 1'",
            "repo_03 1",
            "^$",
            r"\$ bash -c 'echo repo_04 1'",
            "repo_04 1",
            "^$",
            r"\$ bash -c 'echo repo_05 1'",
            "repo_05 1",
            "^$",
            r"\$ bash -c 'echo repo_06 1'",
            "repo_06 1",
            "^$",
            r"\$ bash -c 'echo repo_07 0'",
            "repo_07 0",
            "^$",
            r"\$ bash -c 'echo repo_bare_00 1'",
            "repo_bare_00 1",
            "^$",
            r"\$ bash -c 'echo repo_bare_06 1'",
            "repo_bare_06 1",
            "^$",
            r"\$ bash -c 'echo repo_11 1'",
            "repo_11 1",
        }
        stderr: {}
    );
}

#[test]
fn bash_quiet_mode_suppresses_child_output() {
    gitter_test!(
        args:  {"exec", "-d", "3", "-i", "never", "-f", "path:.local+", "-q", "bash", "-c", "echo {_name_} {_commit:c_}"}
        stdout: {
            r"\$ bash -c 'echo repo_00 1'",
            r"\$ bash -c 'echo repo_02 1'",
            r"\$ bash -c 'echo repo_03 1'",
            r"\$ bash -c 'echo repo_04 1'",
            r"\$ bash -c 'echo repo_05 1'",
            r"\$ bash -c 'echo repo_06 1'",
            r"\$ bash -c 'echo repo_07 0'",
            r"\$ bash -c 'echo repo_bare_00 1'",
            r"\$ bash -c 'echo repo_bare_06 1'",
            r"\$ bash -c 'echo repo_11 1'",
        }
        stderr: {}
    );
}

#[test]
fn bash_resolves_repository_path_placeholders() {
    gitter_test!(
        args: {"exec", "-d", "3", "-i", "never", "-c", "never", "-f", "path:.local+", "bash", "-c", "basename {_path:a_}{_name_}" }
        stdout: {
            "repo_00",
            "repo_02",
            "repo_03",
            "repo_04",
            "repo_05",
            "repo_06",
            "repo_07",
            "repo_bare_00",
            "repo_bare_06",
            "repo_11",
        }
        stderr: {}
    );
}

#[test]
fn the_deprecated_command_does_the_same_with_a_warning() {
    let root = temp_dir("bash-deprecated");
    for repo in ["api", "b;touch PWNED"] {
        let init = Command::new("git").args(["init", "-q", repo]).current_dir(&root).status();
        assert!(init.unwrap().success());
    }
    for code in ["echo {_name_} | tr a-z A-Z", "echo \"{_name_}\" >&2", "exit 3"] {
        for option in ["--plain", "-n", "--json", "-q", "-j2"] {
            let (status, out, err) = gitter(&root, &[option, "exec", "bash", "-c", code]);
            let expected = (status, out, format!("{DEPRECATED}{err}"));
            assert_eq!(gitter(&root, &[option, "bash", code]), expected, "{option} {code}");
            assert_eq!(gitter(&root, &["b", option, "--", code]), expected, "{option} {code}");
        }
    }
    assert!(!root.join("b;touch PWNED/PWNED").exists());

    // Options stay options, also with a value that is attached or has the same name.
    let options = ["-t", "bash", "-d1", "bash", "-c", "never", "-f=name:api"];
    let (_, out, _) = gitter(&root, &[&options[..], &["echo", "-d1", "bash"]].concat());
    assert_eq!(out, "bash\n-d1 bash\n");
    // Only the first word is a command.
    for args in [
        &["--plain", "exec", "echo", "bash", "b"][..],
        &["-t", "b", "ls"],
        &["-n", "--", "bash", "x"],
        &["-n", "git", "bash", "x"],
        &["completion", "bash"],
    ] {
        let (status, _, err) = gitter(&root, args);
        assert!(status == 0 && !err.contains("deprecated"), "{args:?}: {err}");
    }
    // Code is required, and a mistyped option is not code.
    for (args, problem) in [(&["bash"][..], "<PROGRAM>"), (&["b", "--dryrun", "x"], "'--dryrun'")] {
        let (status, out, err) = gitter(&root, args);
        assert_eq!((status, out.as_str()), (2, ""), "{args:?}");
        assert!(err.contains(problem), "{err}");
    }

    // It works in saved commands, where it is no mistake, and has the defaults of `exec`.
    fs::create_dir(root.join(".gitter")).unwrap();
    let config = "[defaults.exec]\nplain = true\n[commands.hi]\nrun = [\"bash\", \"echo hi\"]\n";
    fs::write(root.join(".gitter/config.toml"), config).unwrap();
    let expected = (0, "hi\nhi\n".to_string(), DEPRECATED.to_string());
    assert_eq!(gitter(&root, &["bash", "echo hi"]), expected);
    assert_eq!(gitter(&root, &["run", "hi"]), expected);
    assert_eq!(gitter(&root, &["run", "--check"]).0, 0);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_deprecated_command_is_not_suggested() {
    let root = temp_dir("bash-hidden");
    for args in [&["help"][..], &["-h"], &["help", "config"], &["man"]] {
        let (status, out, _) = gitter(&root, args);
        assert_eq!(status, 0, "{args:?}");
        for text in ["\n  bash", "gitter\\-bash", "exec, bash"] {
            assert!(!out.contains(text), "{args:?}: {out}");
        }
    }
    let err = gitter(&root, &["bsh", "x"]).2;
    assert!(!err.contains("gitter bash"), "{err}");
    // Its help is the one of `exec`.
    let (status, help, _) = gitter(&root, &["help", "exec"]);
    let expected = (status, help, DEPRECATED.to_string());
    for args in [
        &["bash", "--help"][..],
        &["b", "--help"],
        &["help", "bash"],
        &["help", "--color=never", "b"],
    ] {
        assert_eq!(gitter(&root, args), expected, "{args:?}");
    }
    fs::remove_dir_all(root).unwrap();
}
