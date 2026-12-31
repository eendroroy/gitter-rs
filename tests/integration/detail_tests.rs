//! Filters, placeholders and orders for branches, tags and other details.
#![cfg(unix)]

use crate::support::{Outcome, git, gitter_command, init, outcome, temp_dir};
use std::fs;
use std::path::{Path, PathBuf};

fn commit(dir: &Path, message: &str) {
    git(dir, &["commit", "-q", "--allow-empty", "-m", message]);
}

/// A directory with these repositories, which have one commit on `main`.
fn workspace(name: &str, repos: &[&str]) -> PathBuf {
    let root = temp_dir(&format!("detail-{name}"));
    for repo in repos {
        init(&root.join(repo));
        git(&root.join(repo), &["symbolic-ref", "HEAD", "refs/heads/main"]);
        commit(&root.join(repo), "one");
    }
    root
}

fn gitter(root: &Path, args: &[&str]) -> Outcome {
    outcome(gitter_command(root).args(args))
}

/// The names of the repositories that match, in one line.
fn names(root: &Path, filter: &str) -> String {
    let (status, out, err) = gitter(root, &["ls", "-f", filter, "-t", "{_name_}"]);
    assert_eq!(status, 0, "{filter} {err}");
    out.trim_end().replace('\n', " ")
}

/// What `list` prints with this line.
fn list(root: &Path, line: &str) -> String {
    gitter(root, &["ls", "-a", "never", "-t", line]).1
}

/// The value of this placeholder in a command.
fn value(root: &Path, repo: &str, placeholder: &str) -> String {
    let filter = format!("name:{repo}");
    let args = ["--plain", "-f", &filter, "exec", "printf", "%s", placeholder];
    let (status, out, err) = gitter(root, &args);
    assert_eq!(status, 0, "{err}");
    out
}

fn json(root: &Path, repo: &str) -> serde_json::Value {
    let (_, out, err) = gitter(root, &["ls", "--json", "-f", &format!("name:{repo}")]);
    let list: serde_json::Value = serde_json::from_str(&out).expect(&err);
    list[0].clone()
}

fn refuses(root: &Path, filter: &str) {
    let (status, _, err) = gitter(root, &["ls", "-f", filter]);
    assert!(status == 2 && err.contains("has an invalid value"), "{filter} {err}");
}

#[test]
fn default_branch_is_that_of_the_remote() {
    let root = temp_dir("detail-default");
    let ws = root.join("ws");
    fs::create_dir(&ws).unwrap();
    for (repo, default) in [("one", "main"), ("two", "master"), ("three", "team/main")] {
        let origin = root.join(repo);
        init(&origin);
        git(&origin, &["symbolic-ref", "HEAD", &format!("refs/heads/{default}")]);
        commit(&origin, "one");
        git(&root, &["clone", "-q", repo, &format!("ws/{repo}")]);
    }
    git(&ws.join("two"), &["switch", "-q", "-c", "fix"]);
    init(&ws.join("alone"));

    assert_eq!(
        list(&ws, "{_name_}={_default_}"),
        "alone=-\none=main\nthree=team/main\ntwo=master\n"
    );
    assert_eq!((value(&ws, "alone", "{_default_}"), names(&ws, "default:")), {
        (String::new(), "one three".to_string())
    });
    assert_eq!(names(&ws, "!default:"), "alone two");
    assert_eq!(json(&ws, "two")["default_branch"], "master");
    assert!(json(&ws, "alone")["default_branch"].is_null());
    refuses(&ws, "default:main");

    // The placeholder goes back to it, whatever it is called.
    let (status, _, err) = gitter(&ws, &["-f", "name:two", "switch", "-q", "{_default_}"]);
    assert_eq!((status, names(&ws, "default:").as_str()), (0, "one three two"), "{err}");

    // On no branch, it has a value, but does not match.
    git(&ws.join("one"), &["checkout", "-q", "--detach"]);
    assert_eq!((value(&ws, "one", "{_default_}").as_str(), names(&ws, "default:").as_str()), {
        ("main", "three two")
    });
    // A branch that is called `default` is nothing special.
    git(&ws.join("alone"), &["symbolic-ref", "HEAD", "refs/heads/default"]);
    commit(&ws.join("alone"), "one");
    assert_eq!((names(&ws, "branch:default"), names(&ws, "default:")), {
        ("alone".to_string(), "three two".to_string())
    });

    // The remote has renamed it, and nobody asked the remote since.
    git(&root.join("three"), &["branch", "-m", "team/main", "trunk"]);
    git(&ws.join("three"), &["fetch", "-q"]);
    assert_eq!(value(&ws, "three", "{_default_}"), "team/main");
    git(&ws.join("three"), &["remote", "set-head", "origin", "--auto"]);
    assert_eq!(value(&ws, "three", "{_default_}"), "trunk");
    // One that does not exist is not known.
    let head = "refs/remotes/origin/HEAD";
    git(&ws.join("three"), &["symbolic-ref", head, "refs/remotes/origin/gone"]);
    assert_eq!(value(&ws, "three", "{_default_}"), "");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn default_branch_follows_the_remote_of_the_current_branch() {
    let root = workspace("default-remotes", &["a"]);
    let a = root.join("a");
    for (remote, default) in [("alpha", "one"), ("origin", "two"), ("zulu", "three")] {
        git(&a, &["remote", "add", remote, "https://example.com/a.git"]);
        git(&a, &["update-ref", &format!("refs/remotes/{remote}/{default}"), "HEAD"]);
        let (head, target) =
            (format!("refs/remotes/{remote}/HEAD"), format!("refs/remotes/{remote}/{default}"));
        git(&a, &["symbolic-ref", &head, &target]);
    }
    assert_eq!(value(&root, "a", "{_default_}"), "two");
    git(&a, &["branch", "-q", "-u", "zulu/three"]);
    assert_eq!(value(&root, "a", "{_default_}"), "three");
    // Two, and none of them is the usual one.
    git(&a, &["branch", "--unset-upstream"]);
    git(&a, &["remote", "remove", "origin"]);
    assert_eq!(value(&root, "a", "{_default_}"), "");
    git(&a, &["remote", "remove", "zulu"]);
    assert_eq!(value(&root, "a", "{_default_}"), "one");
    fs::remove_dir_all(root).unwrap();
}
