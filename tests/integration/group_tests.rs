//! `--group`, which prints each different result once.
#![cfg(unix)]

use crate::support::{Outcome, gitter_command, init, outcome, temp_dir};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Stdio;

/// The repositories `a` to `e`. In `VERSION`, `a`, `c` and `d` have 1, `b` has 2, and `e` has none.
fn workspace(name: &str) -> PathBuf {
    let root = temp_dir(&format!("group-{name}"));
    for (repo, version) in [("a", "1\n"), ("b", "2\n"), ("c", "1\n"), ("d", "1\n"), ("e", "")] {
        init(&root.join(repo));
        if !version.is_empty() {
            fs::write(root.join(repo).join("VERSION"), version).unwrap();
        }
    }
    root
}

fn gitter(root: &Path, args: &[&str]) -> Outcome {
    outcome(gitter_command(root).args(args))
}

const VERSIONS: &str = "[ -e VERSION ] && cat VERSION || { echo none >&2; exit 3; }";

#[test]
fn group_prints_each_result_once_and_then_who_gave_it() {
    let root = workspace("results");
    let expected = "[1] ./a\n1\n\n[2] ./b\n2\n\n[3] ./e  exit status 3\n\n\
        [1] 3 repositories: ./a, ./c, ./d\n[2] 1 repository: ./b\n[3] 1 repository: ./e\n";
    for args in [&["--group", "exec"][..], &["exec", "--group"], &["--group", "-j4", "exec"]] {
        let (status, out, err) = gitter(&root, &[args, &["bash", "-c", VERSIONS]].concat());
        assert_eq!((status, out.as_str()), (1, expected), "{args:?}");
        assert_eq!(err, "none\n4 ok, 1 failed\n");
    }
    // It is still known where it failed.
    assert_eq!(gitter(&root, &["ls", "--failed", "-t", "{_name_}"]).1, "e\n");

    // Without a failure, there are no totals. The largest group comes first in the list.
    let code = "[ {_name_} = a ] && echo first || echo other";
    let (status, out, err) = gitter(&root, &["--group", "exec", "bash", "-c", code]);
    let list = "[2] 4 repositories: ./b, ./c, ./d, ./e\n[1] 1 repository: ./a\n";
    assert_eq!((status, err.as_str()), (0, ""));
    assert_eq!(out, format!("[1] ./a\nfirst\n\n[2] ./b\nother\n\n{list}"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn group_compares_status_and_both_outputs() {
    let root = workspace("compare");
    // The same text with another status, and on the other stream.
    let code = "case {_name_} in a|b) echo x;; c) echo x; exit 1;; *) echo x >&2;; esac";
    let list = |args: &[&str]| {
        let (status, out, _) = gitter(&root, &[args, &["exec", "bash", "-c", code]].concat());
        (status, out.rsplit("\n\n").next().unwrap().to_string())
    };
    let expected =
        "[1] 2 repositories: ./a, ./b\n[3] 2 repositories: ./d, ./e\n[2] 1 repository: ./c\n";
    assert_eq!(list(&["--group"]), (1, expected.to_string()));
    // A status that is accepted is still another result.
    assert_eq!(list(&["--group", "--ok-status", "1"]), (0, expected.to_string()));
    // Without the standard output, status and errors are left.
    let quiet = list(&["--group", "-q"]);
    assert_eq!(quiet, (1, expected.to_string()));

    // These would be equal as text. There is no line break at the end, and the next line is not
    // stuck to it.
    let bytes = "[ {_name_} = a ] && printf '\\377' || printf '\\376'";
    let output = gitter_command(&root).args(["--group", "exec", "bash", "-c", bytes]).output();
    let expected = b"[1] ./a\n\xff\n\n[2] ./b\n\xfe\n\n[2] 4 repositories: ./b, ./c, ./d, ./e\n[1] 1 repository: ./a\n";
    assert_eq!(output.unwrap().stdout, expected);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn group_prints_a_result_before_the_others_have_ended() {
    let root = workspace("early");
    let code = "[ {_name_} != b ] || while [ ! -e ../go ]; do sleep 0.05; done; echo same";
    let mut command = gitter_command(&root);
    command.args(["--group", "exec", "bash", "-c", code]).stdout(Stdio::piped());
    let mut child = command.spawn().unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines().map(Result::unwrap);
    // `b` waits for the file, which is only there after this.
    assert_eq!((lines.next().unwrap(), lines.next().unwrap()), ("[1] ./a".into(), "same".into()));
    fs::write(root.join("go"), "").unwrap();
    let rest: Vec<_> = lines.collect();
    assert_eq!(rest, ["", "[1] 5 repositories: ./a, ./b, ./c, ./d, ./e"]);
    assert!(child.wait().unwrap().success());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn group_counts_what_did_not_run() {
    let root = workspace("not-run");
    let (status, out, err) = gitter(&root, &["--group", "--fail-fast", "exec", "false"]);
    let expected = "[1] ./a  exit status 1\n\n[1] 1 repository: ./a\n";
    assert_eq!((status, out.as_str(), err.as_str()), (1, expected, "4 skipped, 1 failed\n"));

    // One that cannot be opened has a row, as always.
    fs::write(root.join("b/.git/config"), "[broken").unwrap();
    let (status, out, err) = gitter(&root, &["--group", "exec", "echo", "hi"]);
    let expected = "[1] ./a\nhi\n\n[1] 4 repositories: ./a, ./c, ./d, ./e\n";
    assert_eq!((status, out.as_str()), (1, expected));
    assert!(err.starts_with("failed  ./b  ") && err.ends_with("\n4 ok, 1 failed\n"), "{err}");

    // Nothing at all.
    let (status, out, err) = gitter(&root, &["--group", "-f", "name:x", "exec", "echo", "hi"]);
    assert_eq!((status, out.as_str()), (0, ""));
    assert!(err.contains("No repositories match"), "{err}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn group_does_not_let_names_control_the_terminal() {
    let root = temp_dir("group-names");
    init(&root.join("a\u{1b}[2J"));
    let (_, out, _) = gitter(&root, &["--group", "exec", "echo", "hi"]);
    assert!(!out.contains('\u{1b}') && out.contains(r"\u{1b}"), "{out}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn group_refuses_what_it_does_not_use() {
    let root = workspace("refused");
    let touch = ["exec", "touch", "ran"];
    for option in
        [&["--json"][..], &["--plain"], &["-i", "always"], &["-c", "never"], &["-t", "{_name_}"]]
    {
        let after = [&["exec", "--group"], option, &touch[1..]].concat();
        for args in [[&["--group"], option, &touch].concat(), after] {
            let (status, out, err) = gitter(&root, &args);
            assert_eq!((status, out.as_str()), (2, ""), "{args:?}");
            assert!(err.contains("--group` does not use --"), "{err}");
        }
    }
    let (status, _, err) = gitter(&root, &["--group", "ls"]);
    assert!(status == 2 && err.contains("`gitter list` does not use --group"), "{err}");
    assert!(!root.join("a/ran").exists());

    // A dry run is the usual one.
    let dry = gitter(&root, &["-n", "exec", "touch", "ran"]);
    assert_eq!(gitter(&root, &["-n", "--group", "exec", "touch", "ran"]), dry);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn group_is_stronger_than_defaults_but_is_not_one_itself() {
    let root = workspace("defaults");
    fs::create_dir(root.join(".gitter")).unwrap();
    let config = |text: &str| fs::write(root.join(".gitter/config.toml"), text).unwrap();
    let expected = "[1] ./a\nhi\n\n[1] 5 repositories: ./a, ./b, ./c, ./d, ./e\n";
    for default in
        ["plain = true", "show-info = \"always\"\nshow-command = \"never\"\ninfo-template = \"x\""]
    {
        config(&format!("[defaults]\ninfo-template = \"y\"\n[defaults.exec]\n{default}\n"));
        let (status, out, err) = gitter(&root, &["--group", "exec", "echo", "hi"]);
        assert_eq!((status, out.as_str()), (0, expected), "{default} {err}");
    }
    config("[commands.hi]\ngroup = true\nrun = [\"exec\", \"echo\", \"hi\"]\n");
    assert_eq!(gitter(&root, &["run", "hi"]).1, expected);
    config("[defaults.exec]\ngroup = true\n");
    assert_eq!(gitter(&root, &["exec", "echo", "hi"]).0, 2);
    fs::remove_dir_all(root).unwrap();
}
