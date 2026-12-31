//! `gitter tidy`, which deletes branches.
#![cfg(unix)]

use crate::support::{Outcome, git, git_command, gitter_command, outcome, stdout, temp_dir};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

fn commit(dir: &Path, message: &str) {
    git(dir, &["commit", "-q", "--allow-empty", "-m", message]);
}

/// `ws/work`, a clone of `remote.git` on the branch `main`.
fn workspace(name: &str) -> (PathBuf, PathBuf) {
    let root = temp_dir(&format!("tidy-{name}"));
    fs::create_dir(root.join("ws")).unwrap();
    git(&root, &["init", "-q", "-b", "main", "seed"]);
    commit(&root.join("seed"), "one");
    git(&root, &["clone", "-q", "--bare", "seed", "remote.git"]);
    git(&root, &["clone", "-q", "remote.git", "ws/work"]);
    let work = root.join("ws/work");
    (root, work)
}

fn gitter(root: &Path, args: &[&str]) -> Outcome {
    outcome(gitter_command(&root.join("ws")).args(args))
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
        let fetching = args.contains(&"--fetch");
        let note = if fetching { "Fetching in 1 repository ...\n" } else { "" };
        assert_eq!(
            err.strip_prefix(note).expect("the note"),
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
    let mut rebase = git_command(&root.join("rebasing"));
    rebase.env("GIT_SEQUENCE_EDITOR", "echo break >");
    stdout(rebase.args(["rebase", "-q", "-i", "--root"]));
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

#[test]
fn tidy_says_that_git_cannot_be_started() {
    let (root, work) = workspace("no-git");
    git(&work, &["branch", "merged"]);
    let mut command = gitter_command(&root.join("ws"));
    let (status, out, err) = outcome(command.args(["tidy", "--delete"]).env("PATH", ""));
    assert_eq!((status, err.as_str()), (1, "1 failed\n"));
    assert!(out.ends_with("cannot run git: No such file or directory\n"), "{out}");
    assert!(branches(&work).contains("merged"));
    fs::remove_dir_all(root).unwrap();
}

/// Writes `text` to a file, and commits it.
fn write(dir: &Path, file: &str, text: &str) {
    fs::write(dir.join(file), text).unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", file]);
}

/// Pushes the current branch, deletes it on the remote, and goes back to `main`.
fn push_and_delete(work: &Path, name: &str) {
    git(work, &["push", "-q", "-u", "origin", name]);
    git(work, &["push", "-q", "origin", "--delete", name]);
    git(work, &["switch", "-q", "main"]);
}

/// The message differs, as the commit could be the same as the one of the branch otherwise.
fn squash(work: &Path, name: &str) {
    git(work, &["merge", "-q", "--squash", name]);
    git(work, &["commit", "-q", "-m", &format!("squash {name}")]);
}

fn lines(third: &str, last: &str) -> String {
    let middle = "line\n".repeat(20);
    format!("one\n{third}\n{middle}{last}\n")
}

/// The names of all objects that Git has stored.
fn objects(dir: &Path) -> String {
    git(dir, &["cat-file", "--batch-all-objects", "--batch-check"])
}

#[test]
fn tidy_recognizes_squash_merges_and_deletes_them_only_if_asked_to() {
    let (root, work) = workspace("squashed");
    write(&work, "text", &lines("two", "end"));
    git(&work, &["push", "-q"]);
    let start = |name: &str| git(&work, &["switch", "-q", "-c", name, "main"]);

    // A squash merge of two commits, and a rebase merge.
    start("squashed");
    write(&work, "text", &lines("TWO", "end"));
    write(&work, "new", "new");
    push_and_delete(&work, "squashed");
    start("rebased");
    write(&work, "other", "other");
    push_and_delete(&work, "rebased");
    squash(&work, "squashed");
    git(&work, &["cherry-pick", "rebased"]);
    // The default branch goes on in the same file, so that its content must be merged.
    write(&work, "text", &lines("TWO", "END"));

    // Not merged: one more commit, work that was taken back, and a squash merge that was reverted.
    git(&work, &["switch", "-q", "-c", "more", "squashed"]);
    write(&work, "more", "more");
    push_and_delete(&work, "more");
    start("undone");
    write(&work, "undone", "undone");
    git(&work, &["rm", "-q", "undone"]);
    git(&work, &["commit", "-q", "-m", "take it back"]);
    push_and_delete(&work, "undone");
    start("reverted");
    write(&work, "reverted", "reverted");
    push_and_delete(&work, "reverted");
    squash(&work, "reverted");
    git(&work, &["revert", "--no-edit", "HEAD"]);
    // Merged, but the same line has changed again since. This cannot be recognized.
    start("conflict");
    write(&work, "line", "a\n");
    push_and_delete(&work, "conflict");
    squash(&work, "conflict");
    write(&work, "line", "b\n");
    // Still on the remote, so somebody may work on it.
    start("open");
    write(&work, "open", "open");
    git(&work, &["push", "-q", "-u", "origin", "open"]);
    git(&work, &["switch", "-q", "main"]);
    squash(&work, "open");
    git(&work, &["push", "-q"]);

    let found = |out: &str, note: &str| -> Vec<String> {
        let rows = out.lines().filter(|line| line.ends_with(note));
        rows.map(|line| {
            let words: Vec<_> = line.split_whitespace().collect();
            format!("{} {}", words[0], words[2])
        })
        .collect()
    };
    let looks = "looks squash-merged into origin/main";
    let (all, stored) = (branches(&work), objects(&work));

    let (status, out, err) = gitter(&root, &["tidy"]);
    assert_eq!(status, 0, "{err}");
    assert_eq!(found(&out, looks), ["keep rebased", "keep squashed"], "{out}");
    let unmerged = ["keep conflict", "keep more", "keep reverted", "keep undone"];
    assert_eq!(found(&out, "not merged"), unmerged, "{out}");
    assert_eq!(out.lines().count(), 6, "{out}");
    assert_eq!(
        err,
        "6 to keep (dry run, nothing changed)\n  \
         tip: --squashed also selects those that look squash-merged\n"
    );

    let (_, out, err) = gitter(&root, &["tidy", "--squashed"]);
    assert_eq!(found(&out, looks), ["delete rebased", "delete squashed"], "{out}");
    assert!(err.ends_with("tip: `gitter tidy --squashed --delete` deletes them\n"), "{err}");
    gitter(&root, &["-n", "tidy", "--squashed", "--delete"]);
    let (_, out, _) = gitter(&root, &["tidy", "--delete"]);
    assert_eq!(found(&out, looks), ["kept rebased", "kept squashed"], "{out}");
    // Looking neither deletes nor writes anything.
    assert_eq!(branches(&work), all);
    assert_eq!(objects(&work), stored);

    // One that a working tree is on stays.
    let tree = root.join("linked");
    git(&work, &["worktree", "add", "-q", tree.to_str().unwrap(), "rebased"]);
    let (status, out, err) = gitter(&root, &["tidy", "--squashed", "--delete"]);
    assert_eq!((status, err.as_str()), (0, "1 deleted, 4 kept\n"), "{out}");
    assert_eq!(found(&out, looks), ["deleted squashed"], "{out}");
    assert_eq!(branches(&work), "conflict main more open rebased reverted undone");
    fs::remove_dir_all(root).unwrap();
}
