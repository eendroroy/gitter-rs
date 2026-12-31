//! `--hide-empty`, which leaves out what succeeded without output.
#![cfg(unix)]

use crate::support::{Outcome, gitter_command, init, outcome, temp_dir};
use std::fs;
use std::path::{Path, PathBuf};

/// The repositories `a` to `e`.
fn workspace(name: &str) -> PathBuf {
    let root = temp_dir(&format!("hide-empty-{name}"));
    ["a", "b", "c", "d", "e"].iter().for_each(|repo| init(&root.join(repo)));
    root
}

fn gitter(root: &Path, args: &[&str]) -> Outcome {
    outcome(gitter_command(root).args(args))
}

/// `--hide-empty` and a line that is only the name of the repository.
fn hide(root: &Path, args: &[&str], code: &str) -> Outcome {
    let first = ["--hide-empty", "-t", "{_name_}", "-c", "never"];
    gitter(root, &[&first, args, &["exec", "bash", "-c", code]].concat())
}

#[test]
fn hide_empty_leaves_out_successes_without_output() {
    let root = workspace("results");
    // The first and the last are hidden, so there is no empty line at the start.
    let code = "case {_name_} in b) echo one;; d) echo two >&2;; esac";
    for args in [&[][..], &["-j4"], &["--timeout", "1mi"]] {
        let (status, out, err) = hide(&root, args, code);
        assert_eq!((status, out.as_str()), (0, "b\none\n\nd\n"), "{args:?}");
        assert_eq!(err, "two\n\n3 repositories without output\n", "{args:?}");
    }

    // One byte is enough, and none of this is hidden, so there is no last line.
    let (_, out, err) = hide(&root, &["-f", "name:a || name:b"], "printf ' '");
    assert_eq!((out.as_str(), err.as_str()), ("a\n \nb\n ", ""));
    // All are hidden.
    let expected = (0, String::new(), "5 repositories without output\n".to_string());
    assert_eq!(hide(&root, &[], "true"), expected);
    let (_, _, err) = hide(&root, &["-f", "name:a"], "true");
    assert_eq!(err, "1 repository without output\n");
    // Standard output does not count if it is not wanted.
    let (_, out, err) = hide(&root, &["-q"], code);
    assert_eq!((out.as_str(), err.as_str()), ("d\n", "two\n4 repositories without output\n"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn hide_empty_always_shows_failures() {
    let root = workspace("failures");
    let code = "case {_name_} in b) exit 1;; c) exit 2;; esac";
    let (status, out, err) = hide(&root, &[], code);
    assert_eq!((status, out.as_str()), (1, "b\n\nc\n"));
    let expected = "\n3 repositories without output\nfailed  ./b  exit status 1\n\
        failed  ./c  exit status 2\n3 ok, 2 failed\n";
    assert_eq!(err, expected);
    assert_eq!(gitter(&root, &["ls", "--failed", "-t", "{_name_}"]).1, "b\nc\n");

    // A status that is only an answer.
    let (status, out, err) = hide(&root, &["--ok-status", "1"], code);
    assert_eq!((status, out.as_str()), (1, "c\n"));
    assert!(err.starts_with("\n4 repositories without output\nfailed  ./c"), "{err}");

    // What did not run is not without output.
    let (_, _, err) = hide(&root, &["--fail-fast"], code);
    let expected = "\n1 repository without output\nfailed  ./b  exit status 1\n\
        1 ok, 3 skipped, 1 failed\n";
    assert_eq!(err, expected);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn hide_empty_leaves_out_the_group_without_output() {
    let root = workspace("groups");
    let run = |code: &str| {
        gitter(&root, &["--group", "--hide-empty", "--ok-status=1", "exec", "bash", "-c", code])
    };
    let (status, out, err) = run("case {_name_} in b|c) echo x;; d) exit 1;; esac");
    assert_eq!((status, out.as_str()), (0, "2 repositories: ./b, ./c\nx\n"));
    assert_eq!(err, "\n3 repositories without output\n");
    let (_, out, err) = run("[ {_name_} != d ] || exit 2");
    assert_eq!(out, "1 repository: ./d  exit status 2\n");
    assert_eq!(err, "\n4 repositories without output\n4 ok, 1 failed\n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn hide_empty_refuses_what_it_does_not_fit() {
    let root = workspace("refused");
    for option in ["--json", "--plain"] {
        for args in [
            &["--hide-empty", option, "exec", "touch", "ran"][..],
            &["exec", "--hide-empty", option, "touch", "ran"],
            &["--hide-empty", "exec", option, "touch", "ran"],
        ] {
            let (status, out, err) = gitter(&root, args);
            assert_eq!((status, out.as_str()), (2, ""), "{args:?}");
            let expected = format!("`gitter exec --hide-empty` does not use {option}");
            assert!(err.contains(&expected), "{err}");
        }
    }
    for command in [&["ls"][..], &["tidy"], &["meta", "sync"]] {
        let (status, _, err) = gitter(&root, &[&["--hide-empty"], command].concat());
        assert!(status == 2 && err.contains("does not use --hide-empty"), "{err}");
    }
    assert!(!root.join("a/ran").exists());

    // Nobody knows the output in a dry run.
    let dry = gitter(&root, &["-n", "exec", "true"]);
    assert_eq!(gitter(&root, &["-n", "--hide-empty", "exec", "true"]), dry);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn hide_empty_is_stronger_than_plain_as_a_default_but_is_not_one_itself() {
    let root = workspace("defaults");
    fs::create_dir(root.join(".gitter")).unwrap();
    let config = |text: &str| fs::write(root.join(".gitter/config.toml"), text).unwrap();
    config("[defaults.exec]\nplain = true\n");
    let (status, out, _) = gitter(&root, &["--hide-empty", "-f", "name:a", "exec", "echo", "hi"]);
    assert!(status == 0 && out.ends_with("$ echo hi\nhi\n"), "{out}");
    config("[commands.none]\nhide-empty = true\nrun = [\"exec\", \"true\"]\n");
    assert_eq!(gitter(&root, &["run", "none"]).2, "5 repositories without output\n");
    config("[defaults.exec]\nhide-empty = true\n");
    assert_eq!(gitter(&root, &["exec", "true"]).0, 2);
    fs::remove_dir_all(root).unwrap();
}
