//! `gitter man`, which generates man pages.

use assert_cmd::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn directory(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("gitter-man-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

fn gitter(root: &Path, args: &[&str]) -> (i32, String, String) {
    let output = Command::cargo_bin("gitter")
        .unwrap()
        .current_dir(root)
        .env("XDG_CONFIG_HOME", root.join("config"))
        .args(args)
        .output()
        .unwrap();
    let text = |bytes| String::from_utf8(bytes).unwrap();
    (output.status.code().unwrap(), text(output.stdout), text(output.stderr))
}

#[test]
fn man_writes_a_page_for_each_command() {
    let root = directory("all");
    let result = gitter(&root, &["man", "share/man1"]);
    assert_eq!(result, (0, String::new(), String::new()));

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

    // Pages from before are replaced, and `--pwd` applies.
    fs::write(root.join("share/man1/gitter.1"), "old").unwrap();
    assert_eq!(gitter(&root, &["-C", "share", "man", "man1"]).0, 0);
    assert_eq!(page("gitter.1"), main);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn man_does_not_show_the_defaults_of_the_user() {
    let root = directory("defaults");
    let (_, before, _) = gitter(&root, &["man"]);
    fs::create_dir(root.join(".gitter")).unwrap();
    fs::write(root.join(".gitter/config.toml"), "[defaults]\nmax-depth = 7\n").unwrap();
    assert!(gitter(&root, &["--help"]).1.contains("[default: 7]"));
    assert_eq!(gitter(&root, &["man"]), (0, before, String::new()));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn man_reports_a_directory_that_cannot_be_written() {
    let root = directory("file");
    fs::write(root.join("file"), "").unwrap();
    let (status, out, err) = gitter(&root, &["man", "file"]);
    assert_eq!((status, out.as_str()), (1, ""));
    assert!(err.starts_with("error: cannot write man pages to "), "{err}");
    fs::remove_dir_all(root).unwrap();
}
