//! `gitter tidy`, which deletes branches.
#![cfg(unix)]

use assert_cmd::prelude::*;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .envs(crate::GIT_TEST_ENV)
        .output()
        .unwrap();
    assert!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

fn commit(dir: &Path, message: &str) {
    git(dir, &["commit", "-q", "--allow-empty", "-m", message]);
}

/// `ws/work`, a clone of `remote.git` on the branch `main`.
fn workspace(name: &str) -> (PathBuf, PathBuf) {
    let root = std::env::temp_dir().join(format!("gitter-tidy-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("ws")).unwrap();
    git(&root, &["init", "-q", "-b", "main", "seed"]);
    commit(&root.join("seed"), "one");
    git(&root, &["clone", "-q", "--bare", "seed", "remote.git"]);
    git(&root, &["clone", "-q", "remote.git", "ws/work"]);
    let work = root.join("ws/work");
    (root, work)
}

fn gitter(root: &Path, args: &[&str]) -> (i32, String, String) {
    let output = Command::cargo_bin("gitter")
        .unwrap()
        .current_dir(root.join("ws"))
        .envs(crate::GIT_TEST_ENV)
        .args(args)
        .output()
        .unwrap();
    let text = |bytes| String::from_utf8(bytes).unwrap();
    (output.status.code().unwrap(), text(output.stdout), text(output.stderr))
}

fn branches(dir: &Path) -> String {
    git(dir, &["for-each-ref", "--format=%(refname:short)", "refs/heads"]).replace('\n', " ")
}

/// A branch with a commit of its own that is pushed, and then deleted on the remote.
fn gone(work: &Path, name: &str) {
    git(work, &["switch", "-q", "-c", name, "main"]);
    commit(work, name);
    git(work, &["push", "-q", "-u", "origin", name]);
    git(work, &["push", "-q", "origin", "--delete", name]);
    git(work, &["switch", "-q", "main"]);
}

#[test]
fn tidy_deletes_only_what_is_merged_and_only_if_asked_to() {
    let (root, work) = workspace("delete");
    git(&work, &["switch", "-q", "-c", "fix/login"]);
    commit(&work, "fix");
    git(&work, &["switch", "-q", "main"]);
    git(&work, &["merge", "-q", "--no-ff", "-m", "merge", "fix/login"]);
    git(&work, &["push", "-q"]);
    gone(&work, "squashed");
    git(&work, &["branch", "progress", "squashed"]);
    // Merged here, but the remote does not have it.
    git(&work, &["branch", "local"]);
    git(&work, &["switch", "-q", "local"]);
    commit(&work, "local");
    git(&work, &["switch", "-q", "main"]);
    git(&work, &["merge", "-q", "local"]);

    let id = |name: &str| git(&work, &["rev-parse", "--short=12", name]);
    let (fix, squashed) = (id("fix/login"), id("squashed"));
    let rows = |delete: &str, keep: &str| {
        format!(
            "{delete}  ./work  fix/login  {fix}  merged into origin/main\n\
             {keep}  ./work  squashed   {squashed}  upstream is gone, 1 commit not merged\n"
        )
    };
    let all = "fix/login local main progress squashed";
    for args in [&["tidy"][..], &["-n", "tidy", "--delete"], &["tidy", "--fetch"]] {
        let (status, out, err) = gitter(&root, args);
        assert_eq!((status, out), (0, rows("delete", "keep  ")), "{args:?} {err}");
        assert_eq!(
            err,
            "1 to delete, 1 to keep (dry run, nothing changed)\n  tip: `gitter tidy --delete` deletes them\n"
        );
        assert_eq!(branches(&work), all, "{args:?}");
    }
    assert_eq!(gitter(&root, &["-f", "name:other", "tidy", "--delete"]).1, "");
    assert_eq!(branches(&work), all);

    let (status, out, err) = gitter(&root, &["tidy", "--delete"]);
    assert_eq!((status, out), (0, rows("deleted", "kept   ")));
    assert_eq!(err, "1 deleted, 1 kept\n");
    assert_eq!(branches(&work), "local main progress squashed");
    // The commit that was shown brings it back.
    git(&work, &["branch", "fix/login", &fix]);

    let (status, _, err) = gitter(&root, &["-j2", "tidy"]);
    assert!(status == 2 && err.contains("does not use --jobs"), "{err}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn tidy_keeps_branches_that_are_in_use() {
    let (root, work) = workspace("use");
    for name in ["current", "linked", "stale", "rebasing", "free"] {
        git(&work, &["branch", name]);
    }
    let tree = |name: &str| root.join(name).to_str().unwrap().to_string();
    for name in ["linked", "stale", "rebasing"] {
        git(&work, &["worktree", "add", "-q", &tree(name), name]);
    }
    fs::remove_dir_all(root.join("stale")).unwrap();
    // The head is detached during a rebase. It stops at once here.
    commit(&root.join("rebasing"), "more");
    let mut rebase = Command::new("git");
    rebase
        .args(["rebase", "-q", "-i", "--root"])
        .env("GIT_SEQUENCE_EDITOR", "echo break >");
    let done = rebase.current_dir(root.join("rebasing")).envs(crate::GIT_TEST_ENV).output();
    assert!(done.unwrap().status.success());
    git(&work, &["update-ref", "refs/heads/rebasing", "main"]);
    git(&work, &["switch", "-q", "current"]);

    // `main` is the default branch, and not the current one now.
    let (status, out, err) = gitter(&root, &["tidy", "--delete"]);
    assert_eq!((status, err.as_str()), (0, "1 deleted\n"), "{out}");
    assert_eq!(branches(&work), "current linked main rebasing stale");
    let (_, out, err) = gitter(&root, &["tidy"]);
    assert!(out.is_empty() && err.starts_with("No finished branches."), "{out}{err}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn tidy_leaves_repositories_alone_that_it_knows_too_little_about() {
    let (root, work) = workspace("unknown");
    git(&work, &["branch", "old"]);
    git(&work, &["remote", "set-head", "origin", "--delete"]);
    // Without a remote, and a bare clone, which has no copies of the remote's branches.
    git(&root, &["init", "-q", "-b", "main", "ws/alone"]);
    commit(&root.join("ws/alone"), "one");
    git(&root.join("ws/alone"), &["branch", "old"]);
    git(&root, &["clone", "-q", "--bare", "ws/work", "ws/bare.git"]);

    let (status, out, err) = gitter(&root, &["tidy", "--delete"]);
    assert_eq!(
        (status, out.as_str()),
        (0, "skipped  ./work  the default branch of origin is not known\n")
    );
    assert!(err.starts_with("1 skipped\n  tip: `git remote set-head <REMOTE> --auto`"), "{err}");
    for repo in ["work", "alone", "bare.git"] {
        assert_eq!(branches(&root.join("ws").join(repo)), "main old", "{repo}");
    }

    git(&work, &["remote", "set-head", "origin", "--auto"]);
    // A branch that looks like an option is only a name.
    git(&work, &["update-ref", "refs/heads/--all", "main"]);
    assert_eq!(gitter(&root, &["tidy", "--delete"]).0, 0);
    assert_eq!(branches(&work), "main");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn tidy_says_which_branches_it_could_not_delete() {
    let (root, work) = workspace("refused");
    for branch in ["a", "b", "locked"] {
        git(&work, &["branch", branch]);
    }
    commit(&work, "new");
    let new = git(&work, &["rev-parse", "HEAD"]);
    git(&work, &["push", "-q"]);
    // Git refuses to change a branch that another process has locked.
    fs::write(work.join(".git/refs/heads/locked.lock"), "").unwrap();
    // While `a` is deleted, someone else gives `b` another commit.
    let hook = work.join(".git/hooks/reference-transaction");
    fs::create_dir_all(hook.parent().unwrap()).unwrap();
    let code = format!(
        "#!/bin/sh\n[ \"$1\" = committed ] && [ -z \"$MOVED\" ] || exit 0\n\
         MOVED=1 git update-ref refs/heads/b {new}\n"
    );
    fs::write(&hook, code).unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();

    let (status, out, err) = gitter(&root, &["tidy", "--delete"]);
    assert_eq!((status, err.as_str()), (1, "1 deleted, 2 failed\n"), "{out}");
    let line = |branch: &str| {
        let is_row = |line: &&str| line.split_whitespace().nth(2) == Some(branch);
        out.lines().find(is_row).unwrap_or_else(|| panic!("{branch}: {out}"))
    };
    assert!(line("a").starts_with("deleted"), "{out}");
    assert!(line("b").starts_with("failed"), "{out}");
    assert!(line("b").ends_with("it has changed in the meantime"), "{out}");
    assert!(line("locked").starts_with("failed"), "{out}");
    assert!(line("locked").contains("locked.lock"), "{out}");
    assert_eq!(branches(&work), "b locked main");
    assert_eq!(git(&work, &["rev-parse", "b"]), new);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn tidy_deletes_nothing_in_a_damaged_repository() {
    let (root, work) = workspace("damaged");
    git(&root, &["clone", "-q", "remote.git", "ws/other"]);
    for repo in ["work", "other"] {
        git(&root.join("ws").join(repo), &["branch", "old"]);
    }
    // Its commit is missing.
    let broken = work.join(".git/refs/heads/broken");
    fs::write(&broken, format!("{}\n", "1".repeat(40))).unwrap();

    // The other repository is still tidied.
    let (status, out, err) = gitter(&root, &["tidy", "--delete"]);
    assert_eq!((status, err.as_str()), (1, "1 deleted, 1 failed\n"), "{out}");
    assert!(out.lines().any(|line| line.starts_with("failed") && line.contains("./work")), "{out}");
    assert_eq!(branches(&root.join("ws/other")), "main");
    fs::remove_file(broken).unwrap();
    assert_eq!(branches(&work), "main old");
    fs::remove_dir_all(root).unwrap();
}
