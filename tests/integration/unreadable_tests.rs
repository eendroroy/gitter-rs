//! Repositories that are there, but that `gitter` cannot open.

use crate::support::{Outcome, git, gitter_command, init, outcome, temp_dir};
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

const REASON: &str = "cannot be opened: unsupported extension name extensions.other";
const METAFILE: &str = ".gitter.meta.toml";

/// A workspace with `good` and `odd`, which has an extension that libgit2 does not know.
fn workspace(name: &str) -> PathBuf {
    let root = temp_dir(&format!("unreadable-{name}"));
    for repo in ["good", "odd"] {
        let dir = root.join(repo);
        init(&dir);
        git(&dir, &["remote", "add", "origin", &url(repo)]);
    }
    make_odd(&root.join("odd"));
    root
}

/// Git refuses it too, so nothing can be changed there afterwards.
fn make_odd(dir: &Path) {
    git(dir, &["config", "extensions.other", "true"]);
    git(dir, &["config", "core.repositoryFormatVersion", "1"]);
}

fn url(repo: &str) -> String {
    format!("https://example.com/{repo}.git")
}

fn record(root: &Path, repos: &[&str]) {
    let entry = |repo: &&str| format!("[[repos]]\npath = \"{repo}\"\nurl = \"{}\"\n", url(repo));
    let repos: String = repos.iter().map(entry).collect();
    fs::write(root.join(METAFILE), format!("version = 1\n{repos}")).unwrap();
}

fn gitter(root: &Path, args: &[&str]) -> Outcome {
    outcome(gitter_command(root).args(args))
}

fn json_of(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn list_warns_and_shows_the_others() {
    let root = workspace("list");
    let warning = format!("warning: ./odd {REASON}\n");
    for args in [&["ls", "-t", "{_repo_}"][..], &["ls", "--tree", "-t", "{_name_}"]] {
        let (status, out, err) = gitter(&root, args);
        assert!(out.contains("good") && !out.contains("odd"), "{args:?}: {out}");
        assert_eq!((status, err), (0, warning.clone()), "{args:?}");
    }

    let (status, out, err) = gitter(&root, &["ls", "--json"]);
    assert_eq!((status, err), (0, warning.clone()));
    let paths: Vec<_> = json_of(&out)
        .as_array()
        .unwrap()
        .iter()
        .map(|repo| repo["path"].clone())
        .collect();
    assert_eq!(paths, ["good"]);

    // Not "No repositories found", which would be wrong.
    fs::remove_dir_all(root.join("good")).unwrap();
    assert_eq!(gitter(&root, &["ls"]), (0, String::new(), warning));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_repository_that_is_the_workspace_is_named() {
    let root = workspace("self");
    let (status, out, err) = gitter(&root.join("odd"), &["ls"]);
    assert_eq!((status, out, err), (0, String::new(), format!("warning: odd {REASON}\n")));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn commands_count_it_as_failed_and_run_in_the_others() {
    let root = workspace("run");
    let failed = format!("failed  ./odd  {REASON}\n");
    for args in [
        &["exec", "--plain", "git", "--version"][..],
        &["exec", "--plain", "-j2", "git", "--version"],
        &["exec", "--plain", "--fail-fast", "git", "--version"],
    ] {
        let (status, out, err) = gitter(&root, args);
        assert_eq!(out.lines().count(), 1, "{args:?}: {out}");
        assert_eq!((status, err), (1, format!("{failed}1 ok, 1 failed\n")), "{args:?}");
    }

    let (status, out, err) = gitter(&root, &["-n", "status"]);
    assert!(out.contains("$ git status") && !out.contains("odd"), "{out}");
    let note = "1 repository (dry run, nothing run)\n";
    assert_eq!((status, err), (1, format!("{note}{failed}1 failed\n")));

    fs::remove_dir_all(root.join("good")).unwrap();
    let (status, out, err) = gitter(&root, &["status"]);
    assert_eq!((status, out, err), (1, String::new(), format!("{failed}1 failed\n")));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn failed_selects_it_again() {
    let root = workspace("failed");
    assert_eq!(gitter(&root, &["exec", "-q", "git", "--version"]).0, 1);
    let (status, out, err) = gitter(&root, &["ls", "--failed"]);
    assert_eq!((status, out.as_str()), (0, ""));
    assert!(err.ends_with(&format!("warning: ./odd {REASON}\n")), "{err}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn json_results_have_the_reason() {
    let root = workspace("json");
    let odd = json!({
        "path": "odd",
        "command": null,
        "status": null,
        "error": REASON,
        "stdout": null,
        "stderr": null,
    });
    for (args, good) in [
        (&["exec", "--json", "git", "--version"][..], json!(0)),
        (&["exec", "--json", "-n", "git", "--version"], Value::Null),
    ] {
        let (status, out, err) = gitter(&root, args);
        assert_eq!((status, err.as_str()), (1, ""), "{args:?}");
        let results = json_of(&out);
        assert_eq!(results.as_array().unwrap().len(), 2, "{args:?}");
        assert_eq!((&results[0]["path"], &results[0]["status"]), (&json!("good"), &good));
        assert_eq!(results[1], odd, "{args:?}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn nothing_runs_where_the_filter_cannot_be_checked() {
    let root = workspace("filter");
    let warning = format!("warning: ./odd {REASON}, so the filter cannot be checked\n");
    let run = ["-f", "name:good", "exec", "--plain", "git", "--version"];
    let (status, out, err) = gitter(&root, &run);
    assert_eq!(out.lines().count(), 1, "{out}");
    assert_eq!((status, err), (0, warning.clone()));

    let (status, out, err) = gitter(&root, &["ls", "-f", "name:other"]);
    let note = "No repositories match the filter (2 found).\n";
    assert_eq!((status, out, err), (0, String::new(), format!("{warning}{note}")));

    record(&root, &["good", "odd"]);
    for args in [&["meta", "-f", "name:good"][..], &["meta", "sync", "-f", "name:good"]] {
        let (status, out, err) = gitter(&root, args);
        assert!(out.contains("./good") && !out.contains("odd"), "{args:?}: {out}");
        assert_eq!((status, err), (0, format!("{warning}1 ok\n")), "{args:?}");
    }
    let (_, _, err) = gitter(&root, &["meta", "label", "x", "-f", "name:good"]);
    assert!(err.starts_with(&warning), "{err}");
    let metafile = fs::read_to_string(root.join(METAFILE)).unwrap();
    assert_eq!(metafile.matches("labels").count(), 1, "{metafile}");

    // Not recorded, so only the search finds it.
    record(&root, &["good"]);
    let (status, out, err) = gitter(&root, &["meta", "-f", "name:good"]);
    assert_eq!((status, out.as_str()), (0, "ok            ./good  -\n"));
    assert_eq!(err, format!("{warning}1 ok\n"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn tidy_counts_it_as_failed() {
    let root = workspace("tidy");
    let failed = (1, format!("failed  ./odd  {REASON}\n"));
    fs::remove_dir_all(root.join("good")).unwrap();
    let (status, out, err) = gitter(&root, &["tidy"]);
    assert_eq!((status, out), failed);
    assert_eq!(err, "1 failed (dry run, nothing changed)\n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn meta_status_and_sync_say_why_it_failed() {
    let root = workspace("meta");
    record(&root, &["good", "odd"]);
    let odd = |width: usize| format!("{:width$}  ./odd   -  {REASON}\n", "failed");
    for args in [&["meta"][..], &["meta", "sync"], &["meta", "sync", "-n"]] {
        let (status, out, err) = gitter(&root, args);
        assert!(out.contains(&odd(12)), "{args:?}: {out}");
        assert!(status == 1 && err.starts_with("1 ok, 1 failed"), "{args:?}: {err}");
    }

    let (status, out, err) = gitter(&root, &["meta", "--json"]);
    assert_eq!((status, err.as_str()), (1, ""));
    let expected = json!({
        "path": "odd",
        "url": url("odd"),
        "branch": null,
        "status": "failed",
        "actual": null,
        "reason": REASON,
    });
    assert_eq!(json_of(&out)[1], expected);

    // The metafile does not know it, which can be told without opening it.
    record(&root, &["good"]);
    let (status, out, err) = gitter(&root, &["meta"]);
    assert!(out.ends_with("untracked     ./odd\n"), "{out}");
    assert_eq!((status, err.as_str()), (0, "1 ok, 1 untracked\n"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn meta_dump_keeps_its_entry() {
    let root = workspace("dump");
    let skipped = format!("skipped  ./odd  {REASON}\n");
    for args in [
        &["meta", "dump"][..],
        &["meta", "dump", "--prune"],
        &["meta", "dump", "--replace"],
        &["meta", "dump", "--replace", "-f", "name:good"],
    ] {
        record(&root, &["good", "odd"]);
        let (status, out, err) = gitter(&root, args);
        assert!(out.ends_with(&skipped), "{args:?}: {out}");
        assert!(!out.contains("removed"), "{args:?}: {out}");
        assert_eq!(status, 0, "{args:?}: {err}");
        let metafile = fs::read_to_string(root.join(METAFILE)).unwrap();
        assert_eq!(metafile.matches(&url("odd")).count(), 1, "{args:?}: {metafile}");
    }

    // There is nothing to record about it if it was not known.
    record(&root, &["good"]);
    assert_eq!(gitter(&root, &["meta", "dump", "--replace"]).0, 0);
    let metafile = fs::read_to_string(root.join(METAFILE)).unwrap();
    assert!(!metafile.contains("odd"), "{metafile}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_damaged_configuration_is_reported() {
    let root = temp_dir("unreadable-damaged");
    init(&root.join("repo"));
    fs::write(root.join("repo/.git/config"), "[core").unwrap();
    let (status, out, err) = gitter(&root, &["ls"]);
    assert_eq!((status, out.as_str()), (0, ""));
    assert!(err.starts_with("warning: ./repo cannot be opened: "), "{err}");
    assert_eq!(gitter(&root, &["exec", "git", "--version"]).0, 1);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_linked_worktree_of_it_is_not_left_out() {
    let root = temp_dir("unreadable-worktree");
    let odd = root.join("odd");
    init(&odd);
    git(&odd, &["commit", "-q", "--allow-empty", "-m", "one"]);
    git(&odd, &["worktree", "add", "-q", "../linked"]);
    make_odd(&odd);
    let (status, _, err) = gitter(&root, &["ls", "--worktrees"]);
    assert_eq!(status, 0);
    assert_eq!(err, format!("warning: ./linked {REASON}\nwarning: ./odd {REASON}\n"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_reason_cannot_control_the_terminal() {
    let root = workspace("controls");
    let config = root.join("odd/.git/config");
    let text = fs::read_to_string(&config).unwrap();
    let hostile = text.replace("[extensions]", "[extensions \"\u{1b}[2J\"]");
    assert_ne!(text, hostile);
    fs::write(&config, hostile).unwrap();
    let (_, _, err) = outcome(gitter_command(&root).args(["--color", "always", "ls"]));
    assert!(err.contains("\\u{1b}[2J") && !err.contains("\u{1b}[2J"), "{err:?}");
    fs::remove_dir_all(root).unwrap();
}
