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

/// Git needs `HEAD`, `objects` and `refs`, but no `config`.
#[test]
fn a_git_directory_is_one_as_git_sees_it() {
    let root = temp_dir("unreadable-layout");
    git(&root, &["init", "-q", "--bare", "-b", "main", "bare"]);
    fs::remove_file(root.join("bare/config")).unwrap();
    let other = root.join("other");
    fs::create_dir_all(other.join("objects")).unwrap();
    fs::write(other.join("HEAD"), "").unwrap();
    fs::write(other.join("config"), "").unwrap();
    // What is next to it is not its working tree.
    fs::write(root.join("main.rs"), "fn main() {}\n").unwrap();
    let template = "{_repo_} {_bare_} {_dirty_} {_language_}";
    let (status, out, err) = gitter(&root, &["ls", "-t", template]);
    assert_eq!((status, out.as_str(), err.as_str()), (0, "./bare bare -\n", ""));
    fs::remove_dir_all(root).unwrap();
}

/// Directories without permissions. `root` can open these too, so the tests do nothing for it.
#[cfg(unix)]
mod locked {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    const WARNING: &str = "warning: ./locked cannot be opened: Permission denied\n";
    const TIP: &str = "  tip: to leave out such directories, name them in .gitterignore\n";

    fn set_mode(dir: &Path, mode: u32) {
        fs::set_permissions(dir, fs::Permissions::from_mode(mode)).unwrap();
    }

    /// A workspace with `one`, and `three` in `locked`, both recorded.
    struct Workspace {
        root: PathBuf,
        locked: PathBuf,
    }

    impl Workspace {
        /// `None` if permissions do not count.
        fn new(name: &str) -> Option<Self> {
            let root = temp_dir(&format!("locked-{name}"));
            for repo in ["one", "locked/three"] {
                init(&root.join(repo));
                git(&root.join(repo), &["remote", "add", "origin", &url(repo)]);
            }
            record(&root, &["locked/three", "one"]);
            let locked = root.join("locked");
            set_mode(&locked, 0o000);
            let workspace = Workspace { root, locked };
            fs::read_dir(&workspace.locked).is_err().then_some(workspace)
        }

        fn metafile(&self) -> String {
            fs::read_to_string(self.root.join(METAFILE)).unwrap()
        }
    }

    /// Also after a failure, as the directory could not be deleted otherwise.
    impl Drop for Workspace {
        fn drop(&mut self) {
            set_mode(&self.locked, 0o755);
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn a_warning_names_the_directory_once() {
        let Some(ws) = Workspace::new("warning") else { return };
        for args in [
            &["ls", "-t", "{_repo_}"][..],
            &["ls", "-t", "{_repo_}", "-f", "name:one"],
            &["ls", "--long"],
            &["ls", "--json"],
            &["exec", "-q", "git", "--version"],
        ] {
            let (status, out, err) = gitter(&ws.root, args);
            assert!(out.contains("one") && !out.contains("three"), "{args:?}: {out}");
            assert!(err.starts_with(&format!("{WARNING}{TIP}")), "{args:?}: {err}");
            assert_eq!((status, err.matches("locked").count()), (0, 1), "{args:?}: {err}");
        }

        // `--fetch` searches too.
        git(&ws.root.join("one"), &["remote", "remove", "origin"]);
        let (status, _, err) = gitter(&ws.root, &["ls", "--fetch"]);
        assert_eq!((status, err), (0, format!("{WARNING}{TIP}")));
    }

    #[test]
    fn several_directories_share_one_tip() {
        let Some(ws) = Workspace::new("several") else { return };
        let git_dir = ws.root.join("one/.git");
        set_mode(&git_dir, 0o000);
        let (status, out, err) = gitter(&ws.root, &["ls"]);
        set_mode(&git_dir, 0o755);
        assert_eq!((status, out.as_str()), (0, ""));
        for warning in [WARNING, "warning: ./one cannot be opened: Permission denied\n"] {
            assert!(err.contains(warning), "{err}");
        }
        assert_eq!(err.matches("tip:").count(), 1, "{err}");
    }

    /// The search does not open directories at the last level, which is 2 by default.
    #[test]
    fn a_git_directory_at_the_last_level_is_reported_too() {
        let Some(ws) = Workspace::new("last-level") else { return };
        set_mode(&ws.locked, 0o755);
        let git_dir = ws.locked.join("three/.git");
        // Without any permission, and one whose files can be listed, but not read.
        for mode in [0o000, 0o600] {
            set_mode(&git_dir, mode);
            for depth in ["-d2", "-d3"] {
                let (status, out, err) = gitter(&ws.root, &["ls", depth, "-t", "{_repo_}"]);
                assert_eq!((status, out.as_str()), (0, "./one\n"), "{mode:o} {depth}");
                let warning = "warning: ./locked/three cannot be opened: Permission denied\n";
                assert_eq!(err, format!("{warning}{TIP}"), "{mode:o} {depth}");
            }
            let (status, out, _) = gitter(&ws.root, &["meta", "dump", "--replace"]);
            assert_eq!(status, 0);
            assert!(!out.contains("remove"), "{mode:o}: {out}");
            assert!(ws.metafile().contains("locked/three"), "{mode:o}: {}", ws.metafile());
        }
        set_mode(&git_dir, 0o755);
    }

    #[test]
    fn an_ignored_directory_gives_no_warning() {
        let Some(ws) = Workspace::new("ignored") else { return };
        fs::write(ws.root.join(".gitterignore"), "locked\n").unwrap();
        let (status, out, err) = gitter(&ws.root, &["ls", "-t", "{_repo_}"]);
        assert_eq!((status, out.as_str(), err.as_str()), (0, "./one\n", ""));
    }

    #[test]
    fn a_directory_that_is_too_deep_gives_no_warning() {
        let Some(ws) = Workspace::new("deep") else { return };
        let (status, _, err) = gitter(&ws.root, &["ls", "-d0"]);
        assert!(status == 0 && !err.contains("warning"), "{err}");
    }

    #[test]
    fn a_workspace_that_cannot_be_opened_is_an_error() {
        let Some(ws) = Workspace::new("self") else { return };
        let (status, out, err) = gitter(&ws.root, &["-C", "locked", "ls"]);
        assert_eq!((status, out.as_str()), (1, ""));
        assert!(err.starts_with("error: cannot open directory "), "{err}");
        assert!(err.ends_with("locked: Permission denied\n"), "{err}");
    }

    #[test]
    fn dump_keeps_what_may_still_be_there() {
        let Some(ws) = Workspace::new("dump") else { return };
        let gone = format!("remove  ./gone  -  {}\n", url("gone"));
        for option in ["--prune", "--replace"] {
            record(&ws.root, &["gone", "locked/three", "one"]);
            let (status, out, err) = gitter(&ws.root, &["meta", "dump", option, "-n"]);
            assert!(status == 0 && err.starts_with(WARNING), "{option}: {err}");
            assert!(out.contains(&gone) && !out.contains("three"), "{option}: {out}");
            assert_eq!(gitter(&ws.root, &["meta", "dump", option]).0, 0);
            let saved = ws.metafile();
            assert!(saved.contains("locked/three") && !saved.contains("gone"), "{saved}");
        }

        // The user has decided to leave it out, so `--replace` does too.
        fs::write(ws.root.join(".gitterignore"), "locked\n").unwrap();
        assert_eq!(gitter(&ws.root, &["meta", "dump", "--replace"]).0, 0);
        assert!(!ws.metafile().contains("three"), "{}", ws.metafile());
    }

    #[test]
    fn dump_removes_an_entry_below_a_file() {
        let root = temp_dir("locked-file");
        record(&root, &["file/repo"]);
        fs::write(root.join("file"), "").unwrap();
        let (status, out, _) = gitter(&root, &["meta", "dump", "--prune"]);
        assert!(status == 0 && out.starts_with("removed  ./file/repo"), "{out}");
        fs::remove_dir_all(root).unwrap();
    }
}
