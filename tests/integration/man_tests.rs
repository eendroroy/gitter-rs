//! `gitter man`, which generates man pages.

use crate::support::{Outcome, gitter_command, outcome, temp_dir};
use std::fs;
use std::path::Path;

fn gitter(root: &Path, args: &[&str]) -> Outcome {
    outcome(gitter_command(root).env("XDG_CONFIG_HOME", root.join("config")).args(args))
}

#[test]
fn man_writes_a_page_for_each_command() {
    let root = temp_dir("man-all");
    let (status, out, err) = gitter(&root, &["man", "--write", "share/man1"]);
    let count = fs::read_dir(root.join("share/man1")).unwrap().count();
    assert_eq!((status, err), (0, format!("{count} created\n")));
    assert_eq!(out.lines().count(), count);
    assert!(out.ends_with("created   share/man1/gitter.1\n"), "{out}");

    let page = |name: &str| fs::read_to_string(root.join("share/man1").join(name)).unwrap();
    // It is the page that is printed without a directory.
    let main = page("gitter.1");
    assert_eq!(gitter(&root, &["man"]), (0, main.clone(), String::new()));
    assert!(main.contains(".TH gitter 1"), "{main}");
    // Each page that it refers to exists.
    for name in [
        "list",
        "git",
        "exec",
        "bash",
        "script",
        "run",
        "tidy",
        "meta",
        "completion",
        "man",
        "help",
    ] {
        assert!(main.contains(&format!("gitter\\-{name}(1)")), "{name}: {main}");
        assert!(page(&format!("gitter-{name}.1")).contains(".SH SYNOPSIS"), "{name}");
    }
    assert!(page("gitter-meta-sync.1").contains("no\\-checkout"));
    // Like the help, without options that the command does not use, and hidden values.
    assert!(!page("gitter-meta-sync.1").contains("quiet"));
    assert!(!page("gitter-completion.1").contains("saved"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn man_replaces_pages_only_with_force() {
    let root = temp_dir("man-force");
    let directory = root.join("share/man1");
    let page = |name: &str| fs::read_to_string(directory.join(name)).unwrap();
    // `--pwd` applies.
    let write = ["-C", "share", "man", "--write", "man1"];
    assert_eq!(gitter(&root, &write).0, 0);
    let (main, list) = (page("gitter.1"), page("gitter-list.1"));
    let count = fs::read_dir(&directory).unwrap().count();

    // Pages that are the same need no `--force`.
    assert_eq!(gitter(&root, &write), (0, String::new(), format!("{count} ok\n")));

    fs::write(directory.join("gitter.1"), "old").unwrap();
    fs::write(directory.join("other.1"), "other").unwrap();
    fs::remove_file(directory.join("gitter-list.1")).unwrap();
    let refused = "error: nothing was written, as pages differ\n  share/man1/gitter.1\n  \
                   tip: replace them with --force\n";
    let planned = "create   share/man1/gitter-list.1\nreplace  share/man1/gitter.1\n";
    let total = format!("{} ok, 1 to create, 1 to replace (dry run, nothing changed)\n", count - 2);
    let force = [&write[..], &["--force"]].concat();
    for (args, expected) in [
        (write.to_vec(), (1, String::new(), refused.to_string())),
        ([&write[..], &["-n"]].concat(), (1, String::new(), refused.to_string())),
        ([&force[..], &["--dry-run"]].concat(), (0, planned.to_string(), total.clone())),
        ([&["-n"], &force[..]].concat(), (0, planned.to_string(), total)),
    ] {
        assert_eq!(gitter(&root, &args), expected, "{args:?}");
        assert_eq!(page("gitter.1"), "old", "{args:?}");
        assert!(!directory.join("gitter-list.1").exists(), "{args:?}");
    }

    let done = "created   share/man1/gitter-list.1\nreplaced  share/man1/gitter.1\n";
    let total = format!("{} ok, 1 created, 1 replaced\n", count - 2);
    assert_eq!(gitter(&root, &force), (0, done.to_string(), total));
    assert_eq!((page("gitter.1"), page("gitter-list.1")), (main, list));
    assert_eq!(page("other.1"), "other");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn man_writes_only_if_asked_to() {
    let root = temp_dir("man-ask");
    for args in [&["man", "--write", "new/man1", "-n"][..], &["-n", "man", "--write", "new/man1"]] {
        let (status, out, err) = gitter(&root, args);
        assert_eq!(status, 0, "{err}");
        assert!(out.ends_with("create   new/man1/gitter.1\n"), "{out}");
        assert!(err.ends_with(" to create (dry run, nothing changed)\n"), "{err}");
    }
    for (args, expected) in [
        (
            &["man", "new"][..],
            "error: `gitter man` writes pages only with --write\n  \
             tip: use `gitter man --write <DIRECTORY>`\n",
        ),
        (&["-n", "man"], "error: `gitter man` does not use --dry-run\n  tip: it is for --write\n"),
        (
            &["man", "new", "--write", "new"],
            "error: the argument '[DIRECTORY]' cannot be used with",
        ),
        (&["man", "--write"], "error: a value is required for '--write <DIRECTORY>'"),
        (&["man", "--force"], "error: the following required arguments were not provided"),
        (&["man", "-n"], "error: the following required arguments were not provided"),
    ] {
        let (status, out, err) = gitter(&root, args);
        assert_eq!((status, out.as_str()), (2, ""), "{args:?}");
        assert!(err.starts_with(expected), "{args:?}: {err}");
    }
    assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn man_does_not_show_the_defaults_of_the_user() {
    let root = temp_dir("man-defaults");
    let (_, before, _) = gitter(&root, &["man"]);
    fs::create_dir(root.join(".gitter")).unwrap();
    fs::write(root.join(".gitter/config.toml"), "[defaults]\nmax-depth = 7\n").unwrap();
    assert!(gitter(&root, &["--help"]).1.contains("[default: 7]"));
    assert_eq!(gitter(&root, &["man"]), (0, before, String::new()));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn man_reports_a_directory_that_cannot_be_written() {
    let root = temp_dir("man-file");
    fs::write(root.join("file"), "").unwrap();
    let (status, out, err) = gitter(&root, &["man", "--write", "file"]);
    assert_eq!((status, out.as_str()), (1, ""));
    assert!(err.starts_with("error: cannot write man pages to "), "{err}");
    assert!(!err.contains("os error"), "{err}");
    fs::remove_dir_all(root).unwrap();
}
