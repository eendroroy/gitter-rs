//! Linked worktrees, which have a `.git` file.
#![cfg(unix)]

use assert_cmd::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn git(dir: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "protocol.file.allow=always"])
        .args(args)
        .current_dir(dir)
        .envs(crate::GIT_TEST_ENV)
        .output()
        .unwrap();
    assert!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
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

fn repository(root: &Path, path: &str) -> PathBuf {
    let dir = root.join(path);
    fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q", "-b", "main"]);
    git(&dir, &["commit", "-q", "--allow-empty", "-m", "one"]);
    dir
}

/// In `ws`: `api` with the worktrees `api-fix` and one outside, `web-fix` of a repository outside,
/// one whose repository is gone, and a submodule in `api`.
fn workspace(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("gitter-worktree-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    let api = repository(&root, "ws/api");
    git(&api, &["worktree", "add", "-q", "-b", "fix", "../api-fix"]);
    git(&api, &["worktree", "add", "-q", "-b", "far", "../../api-far"]);
    let web = repository(&root, "web");
    git(&web, &["worktree", "add", "-q", "-b", "fix", "../ws/web-fix"]);
    let gone = repository(&root, "gone");
    git(&gone, &["worktree", "add", "-q", "-b", "fix", "../ws/gone-fix"]);
    fs::remove_dir_all(gone).unwrap();
    git(&api, &["submodule", "--quiet", "add", "../../web", "module"]);
    git(&api, &["commit", "-q", "-m", "module"]);
    root
}

#[test]
fn worktrees_are_listed_only_if_asked_to() {
    let root = workspace("list");
    let names = |args: &[&str]| {
        let (status, out, err) = gitter(&root, &[&["ls", "-t", "{_name_}"], args].concat());
        assert_eq!((status, err.as_str()), (0, ""), "{args:?}");
        out.replace('\n', " ")
    };
    assert_eq!(names(&[]), "api ");
    assert_eq!(names(&["--worktrees"]), "api api-fix web-fix ");
    assert_eq!(names(&["--worktrees", "-f", "worktree:"]), "api-fix web-fix ");
    assert_eq!(names(&["--worktrees", "-f", "!worktree:"]), "api ");
    assert_eq!(names(&["--worktrees", "-f", "worktree:api"]), "api-fix ");
    fs::write(root.join("ws/api-fix/new"), "").unwrap();
    assert_eq!(names(&["--worktrees", "-f", "dirty:"]), "api-fix ");

    // The usual line has a column more, but only with the option and without another template.
    let columns = |args: &[&str]| {
        let (_, out, _) = gitter(&root, args);
        out.lines()
            .map(|line| line.split("  ").last().unwrap().trim().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(columns(&["ls", "--worktrees"]), ["-", "api", "web"]);
    assert_eq!(columns(&["ls"]), ["indrajit"]);

    let (_, out, _) = gitter(&root, &["ls", "--worktrees", "--json"]);
    let list: serde_json::Value = serde_json::from_str(&out).unwrap();
    let main = |index: usize| list[index]["worktree_of"].clone();
    let web = root.join("web").to_str().unwrap().to_string();
    assert_eq!([main(0), main(1), main(2)], [serde_json::json!(null), "api".into(), web.into()]);
    let (_, out, _) = gitter(&root, &["ls", "--worktrees", "--long", "-f", "worktree:api"]);
    assert!(out.contains("\n  main      ./api  this is a linked worktree of it\n"), "{out}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn commands_run_in_worktrees_only_if_asked_to() {
    let root = workspace("run");
    let code = ["rev-parse", "--abbrev-ref", "HEAD"];
    assert_eq!(gitter(&root, &[&["--plain"], &code[..]].concat()).1, "main\n");
    let all = gitter(&root, &[&["--plain", "--worktrees"], &code[..]].concat());
    assert_eq!(all.1, "main\nfix\nfix\n");

    // They cannot be cloned, so the metafile never has them.
    git(&root.join("ws/api"), &["remote", "add", "origin", "../../web"]);
    assert_eq!(gitter(&root, &["meta", "dump"]).2, "1 added\n");
    for command in ["meta", "tidy"] {
        let (status, _, err) = gitter(&root, &["--worktrees", command]);
        assert!(status == 2 && err.contains("does not use --worktrees"), "{err}");
    }

    // Fetched once: a hook of git counts.
    let log = root.join("log");
    let pack = format!("echo x >> '{}'; git-upload-pack", log.display());
    git(&root.join("ws/api"), &["config", "remote.origin.uploadpack", &pack]);
    let (status, _, err) = gitter(&root, &["ls", "--worktrees", "--fetch"]);
    assert_eq!((status, err.as_str()), (0, ""));
    assert_eq!(fs::read_to_string(log).unwrap(), "x\n");
    fs::remove_dir_all(root).unwrap();
}
