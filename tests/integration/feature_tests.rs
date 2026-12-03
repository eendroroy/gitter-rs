use assert_cmd::prelude::*;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn git(dir: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "commit.gpgsign=false", "-C"])
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "git {:?}", args);
}

fn gitter(dir: &Path, args: &[&str]) -> Output {
    Command::cargo_bin("gitter")
        .unwrap()
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap()
}

/// `work` is one commit ahead of its upstream with one stash; `plain` has neither.
fn workspace(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("gitter-feat-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for repo in ["work", "plain"] {
        let dir = root.join(repo);
        fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init", "-q", "-b", "main"]);
        git(&dir, &["config", "user.name", "Ada"]);
        git(&dir, &["config", "user.email", "ada@example.com"]);
        git(&dir, &["commit", "-q", "--allow-empty", "-m", "one"]);
    }
    let work = root.join("work");
    git(&work, &["branch", "base"]);
    git(&work, &["branch", "--set-upstream-to=base"]);
    git(&work, &["commit", "-q", "--allow-empty", "-m", "two"]);
    git(&work, &["remote", "add", "origin", "https://example.com/team/work.git"]);
    fs::write(work.join("file"), "x").unwrap();
    git(&work, &["stash", "push", "-q", "-u"]);
    root
}

fn names(root: &Path, filter: &str) -> Vec<String> {
    let o = gitter(root, &["-f", filter, "-t", "{_name_}", "-s", "{_name_}", "ls"]);
    assert!(o.status.success(), "{filter}");
    String::from_utf8_lossy(&o.stdout)
        .lines()
        .map(|l| l.replace(|c: char| c.is_whitespace(), ""))
        .collect()
}

#[test]
fn filters_by_tracking_stash_state_remote_and_author() {
    let root = workspace("filter");
    for filter in ["ahead:", "ahead:1", "ahead:<2", "stash:", "behind:0", "remote:+team+"] {
        assert_eq!(names(&root, filter), ["work"], "{filter}");
    }
    for filter in ["ahead:>1", "behind:", "state:", "state:rebase", "author:nobody"] {
        assert!(names(&root, filter).is_empty(), "{filter}");
    }
    for filter in ["author:Ada", "author:+@example.com", "!state:"] {
        assert_eq!(names(&root, filter), ["plain", "work"], "{filter}");
    }
    assert!(!gitter(&root, &["-f", "ahead:x", "ls"]).status.success());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn dry_run_prints_commands_without_running_them() {
    let root = workspace("dry");
    fs::write(root.join("s.sh"), "touch MARK\n").unwrap();
    let script = root.join("s.sh");
    let script = script.to_str().unwrap();
    for args in [
        &["--dry-run", "branch", "MARK"][..],
        &["git", "--dry-run", "branch", "MARK"],
        &["-n", "exec", "touch", "MARK"],
        &["exec", "--dry-run", "touch", "MARK"],
        &["bash", "-n", "touch MARK"],
        &["script", "--dry-run", "-S", "bash", script],
        &["script", "--dry-run", "-P", "-S", "bash", script],
    ] {
        let o = gitter(&root, &[&["-c", "never"][..], args].concat());
        assert!(o.status.success(), "{args:?}");
        assert!(String::from_utf8_lossy(&o.stdout).contains("$ "), "{args:?}");
        assert!(!root.join("work/MARK").exists(), "{args:?} ran");
        assert!(!root.join("work/.git/refs/heads/MARK").exists(), "{args:?} ran");
    }
    let o = gitter(&root, &["--dry-run", "meta", "init"]);
    assert!(!o.status.success());
    assert!(!root.join(".gitter.meta.toml").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn list_and_meta_status_print_json() {
    let root = workspace("json");
    let o = gitter(&root, &["-s", "{_name_}", "ls", "--json"]);
    let list: Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(list[0]["name"], "plain");
    assert_eq!(list[0]["ahead"], Value::Null);
    assert_eq!(list[1]["ahead"], 1);
    assert_eq!(list[1]["stash_count"], 1);
    assert_eq!(list[1]["commit"]["summary"], "two");

    fs::write(
        root.join(".gitter.meta.toml"),
        "version = 1\n[[repos]]\npath = \"gone\"\nurl = \"u\"\n",
    )
    .unwrap();
    let o = gitter(&root, &["meta", "status", "--json"]);
    assert!(!o.status.success());
    let status: Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(status[0]["status"], "missing");
    assert_eq!(status[1]["status"], "untracked");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn filter_values_can_be_quoted() {
    let root = workspace("quote");
    git(
        &root.join("work"),
        &["commit", "-q", "--allow-empty", "--author=Mary O'Neil (QA) <m@x>", "-m", "q"],
    );
    for filter in [
        "author:\"Mary O'Neil (QA)\"",
        "author:+\"Neil (Q\"+",
        "author:\"Mary \"+ && ahead:",
        "author:+O'Neil+",
    ] {
        assert_eq!(names(&root, filter), ["work"], "{filter}");
    }
    for filter in ["author:\"Ada", "!author:'Ada"] {
        let o = gitter(&root, &["-f", filter, "ls"]);
        assert!(!o.status.success(), "{filter}");
        assert!(o.stdout.is_empty(), "{filter}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn json_branch_distinguishes_detached_from_unborn() {
    let root = workspace("head");
    git(&root.join("plain"), &["checkout", "-q", "--detach"]);
    git(&root.join("work"), &["checkout", "-q", "-b", "detached"]);
    fs::create_dir_all(root.join("unborn")).unwrap();
    git(&root.join("unborn"), &["init", "-q"]);
    let o = gitter(&root, &["-s", "{_name_}", "ls", "--json"]);
    let list: Value = serde_json::from_slice(&o.stdout).unwrap();
    for (index, detached) in [(0, true), (1, false)] {
        assert_eq!(list[index]["branch"], Value::Null);
        assert_eq!(list[index]["detached"], detached);
    }
    assert_eq!(list[2]["branch"], "detached");
    assert_eq!(list[2]["detached"], false);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn missing_script_is_an_error_not_a_panic() {
    let root = workspace("noscript");
    for args in [
        &["script", "nope.sh"][..],
        &["script", "-P", "nope.sh"],
        &["script", "-n", "nope.sh"],
        &["script", "-n", "-P", "nope.sh"],
    ] {
        let o = gitter(&root, args);
        assert_eq!(o.status.code(), Some(1), "{args:?}");
        assert!(String::from_utf8_lossy(&o.stderr).contains("Unable to read script"), "{args:?}");
        assert!(o.stdout.is_empty(), "{args:?}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_branch_named_detached_is_not_a_detached_head() {
    let root = workspace("named");
    let work = root.join("work");
    git(&work, &["checkout", "-q", "-b", "detached"]);

    assert!(gitter(&root, &["-f", "name:work", "meta", "dump"]).status.success());
    let meta = fs::read_to_string(root.join(".gitter.meta.toml")).unwrap();
    assert!(meta.contains("branch = \"detached\""), "{meta}");
    assert!(gitter(&root, &["meta", "status"]).status.success());

    git(&work, &["checkout", "-q", "--detach"]);
    let o = gitter(&root, &["meta", "status"]);
    assert!(String::from_utf8_lossy(&o.stdout).contains("wrong-branch"));
    assert!(!o.status.success());
    fs::remove_dir_all(root).unwrap();
}
