use crate::support::{git, git_command, gitter_command, init, temp_dir};
use std::fs;
use std::path::PathBuf;
use std::process::Output;

/// Isolated workspace with one local "remote" repository to clone from.
struct Sandbox {
    root: PathBuf,
    ws: PathBuf,
    remote: String,
}

impl Sandbox {
    fn new(name: &str) -> Self {
        let root = temp_dir(&format!("meta-{name}"));
        let ws = root.join("ws");
        let remote = root.join("remote");
        fs::create_dir(&ws).unwrap();
        init(&remote);
        git(&remote, &["commit", "-q", "--allow-empty", "-m", "init"]);
        git(&remote, &["branch", "dev"]);
        Sandbox {
            root,
            ws,
            remote: remote.to_string_lossy().to_string(),
        }
    }

    fn gitter(&self, args: &[&str]) -> Output {
        gitter_command(&self.ws).arg("meta").args(args).output().unwrap()
    }

    fn git(&self, args: &[&str]) -> Output {
        git_command(&self.ws).args(args).output().unwrap()
    }

    fn metafile(&self) -> String {
        fs::read_to_string(self.ws.join(".gitter.meta.toml")).unwrap()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string()
}

fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).to_string()
}

#[test]
fn meta_without_a_subcommand_shows_the_status() {
    let sb = Sandbox::new("nosub");
    let o = sb.gitter(&[]);
    assert!(!o.status.success());
    assert!(err(&o).contains("gitter meta init"), "{}", err(&o));

    sb.gitter(&["add", &sb.remote, "-N", "lib"]);
    let o = sb.gitter(&[]);
    assert!(!o.status.success());
    assert_eq!(out(&o), "missing       ./lib  -\n");
    assert_eq!(err(&o), "1 missing\n");
}

#[test]
fn meta_rows_are_aligned_unless_told_otherwise() {
    let sb = Sandbox::new("align");
    sb.gitter(&["add", "u1", "-N", "a", "-b", "main"]);
    sb.gitter(&["add", "u2", "-p", "libs", "-N", "b"]);

    let o = sb.gitter(&["list"]);
    assert_eq!(out(&o), "./a       main  u1\n./libs/b  -     u2\n");
    let o = sb.gitter(&["list", "--align", "never"]);
    assert_eq!(out(&o), "./a  main  u1\n./libs/b  -  u2\n");
}

#[test]
fn meta_list_prints_json() {
    let sb = Sandbox::new("listjson");
    sb.gitter(&["init"]);
    assert_eq!(out(&sb.gitter(&["list", "--json"])), "[]\n");

    sb.gitter(&["add", "u", "-N", "a"]);
    let list: serde_json::Value =
        serde_json::from_slice(&sb.gitter(&["list", "--json"]).stdout).unwrap();
    assert_eq!(
        list,
        serde_json::json!([{ "path": "a", "labels": [], "url": "u", "branch": null, "clone": null }])
    );
}

#[test]
fn meta_dump_reports_every_change_it_makes() {
    let sb = Sandbox::new("dumpdiff");
    sb.gitter(&["add", "u", "-N", "gone"]);
    sb.gitter(&["add", &sb.remote, "-N", "lib", "-b", "dev"]);
    assert!(sb.git(&["clone", "-q", &sb.remote, "lib"]).status.success());
    assert!(sb.git(&["init", "-q", "local"]).status.success());
    let before = sb.metafile();

    let o = sb.gitter(&["dump", "--replace", "--dry-run"]);
    let rows = out(&o);
    assert!(rows.contains("remove  ./gone "), "{rows}");
    assert!(rows.contains("update  ./lib ") && rows.contains("(branch was dev)"), "{rows}");
    assert!(rows.contains("skip    ./local") && rows.contains("no remote"), "{rows}");
    assert_eq!(err(&o), "1 to update, 1 to remove, 1 to skip (dry run, nothing changed)\n");
    assert_eq!(sb.metafile(), before);

    let o = sb.gitter(&["dump", "--replace"]);
    assert_eq!(err(&o), "1 updated, 1 removed, 1 skipped\n");
    fs::remove_dir_all(sb.ws.join("local")).unwrap();
    let o = sb.gitter(&["dump"]);
    assert_eq!((out(&o).as_str(), err(&o).as_str()), ("", "The metafile is up to date.\n"));
}

#[test]
fn meta_init_creates_and_refuses_overwrite() {
    let sb = Sandbox::new("init");
    assert!(sb.gitter(&["init"]).status.success());
    assert!(sb.metafile().contains("version = 1"));

    let o = sb.gitter(&["init"]);
    assert!(!o.status.success());
    assert!(err(&o).contains("already exists"));
    assert!(sb.gitter(&["init", "--force"]).status.success());
}

#[test]
fn meta_add_creates_file_and_detects_duplicates() {
    let sb = Sandbox::new("add");
    let o = sb.gitter(&["add", &sb.remote, "-p", "libs", "-N", "lib", "-b", "dev"]);
    assert!(o.status.success(), "{}", err(&o));
    let file = sb.metafile();
    assert!(file.contains("path = \"libs/lib\""));
    assert!(file.contains("branch = \"dev\""));

    let o = sb.gitter(&["add", &sb.remote, "-p", "libs", "-N", "lib"]);
    assert!(!o.status.success());
    assert!(err(&o).contains("already exists in the metafile"));
}

#[test]
fn meta_add_rejects_paths_outside_the_workspace() {
    let sb = Sandbox::new("escape");
    let o = sb.gitter(&["add", &sb.remote, "-p", "../outside", "-N", "repo"]);

    assert!(!o.status.success());
    assert!(err(&o).contains("must stay inside the workspace"));
    assert!(!sb.ws.join(".gitter.meta.toml").exists());
}

#[test]
fn meta_add_dry_run_writes_nothing() {
    let sb = Sandbox::new("adddry");
    let o = sb.gitter(&["add", &sb.remote, "--dry-run", "--clone"]);
    assert!(o.status.success());
    assert!(out(&o).contains("clone  ./remote"));
    assert!(!sb.ws.join(".gitter.meta.toml").exists());
    assert!(!sb.ws.join("remote").exists());
}

#[test]
fn meta_add_reports_custom_file_write_failures() {
    let sb = Sandbox::new("write-fail");
    let file = "missing/blocked.toml";

    let o = sb.gitter(&["add", &sb.remote, "-N", "lib", "--file", file]);

    assert!(!o.status.success());
    assert!(err(&o).contains("cannot write metafile"));
    assert!(err(&o).contains(file));
}

#[test]
fn meta_add_clone_checks_out_branch() {
    let sb = Sandbox::new("addclone");
    let o = sb.gitter(&["add", &sb.remote, "-N", "r", "-b", "dev", "--clone"]);
    assert!(o.status.success(), "{}", err(&o));
    let head = fs::read_to_string(sb.ws.join("r/.git/HEAD")).unwrap();
    assert!(head.contains("refs/heads/dev"));
}

#[test]
fn meta_add_reports_git_checkout_failures() {
    let sb = Sandbox::new("add-fail");
    let o = sb.gitter(&["add", &sb.remote, "-N", "lib", "-b", "missing", "--clone"]);

    assert!(!o.status.success());
    assert!(err(&o).contains("pathspec"));
    assert!(sb.ws.join("lib/.git").exists());
    assert!(sb.metafile().contains("path = \"lib\""));
}

#[test]
fn meta_remove_by_name_and_path() {
    let sb = Sandbox::new("remove");
    sb.gitter(&["add", &sb.remote, "-N", "one"]);
    sb.gitter(&["add", &sb.remote, "-p", "sub", "-N", "two"]);

    let o = sb.gitter(&["remove", "one", "--dry-run"]);
    assert!(o.status.success());
    assert!(sb.metafile().contains("path = \"one\""));

    assert!(sb.gitter(&["rm", "one", "sub/two"]).status.success());
    assert!(!sb.metafile().contains("path ="));

    let o = sb.gitter(&["rm", "ghost"]);
    assert!(!o.status.success());
    assert!(err(&o).contains("not in the metafile"));
}

#[test]
fn meta_remove_rejects_ambiguous_names() {
    let sb = Sandbox::new("ambiguous");
    sb.gitter(&["add", &sb.remote, "-p", "one", "-N", "same"]);
    sb.gitter(&["add", &sb.remote, "-p", "two", "-N", "same"]);

    let o = sb.gitter(&["remove", "same"]);
    assert!(!o.status.success());
    assert!(err(&o).contains("same is ambiguous\n  tip: use the full path\n"));
}

#[test]
fn meta_list_reports_missing_file_and_lists_recorded_repositories() {
    let sb = Sandbox::new("list");
    let o = sb.gitter(&["list"]);
    assert!(!o.status.success());
    assert!(err(&o).starts_with("error: no metafile at "));

    sb.gitter(&["add", &sb.remote, "-N", "one"]);
    let o = sb.gitter(&["ls"]);
    assert!(o.status.success());
    assert!(out(&o).contains("one"));
}

#[test]
fn meta_list_and_sync_report_empty_metafiles() {
    let sb = Sandbox::new("empty");
    assert!(sb.gitter(&["init"]).status.success());

    let listed = sb.gitter(&["list"]);
    assert!(listed.status.success());
    assert!(err(&listed).contains("No repositories recorded"));

    let restored = sb.gitter(&["sync"]);
    assert!(restored.status.success());
    assert!(err(&restored).contains("No repositories recorded"));
}

#[test]
fn meta_rejects_a_metafile_from_a_newer_version() {
    let sb = Sandbox::new("future-version");
    fs::write(sb.ws.join(".gitter.meta.toml"), "version = 99\nrepos = []\n").unwrap();

    let o = sb.gitter(&["list"]);
    assert!(!o.status.success());
    assert!(err(&o).contains("supports up to 3"));
}

#[test]
fn meta_corrupt_file_is_an_error_not_empty() {
    let sb = Sandbox::new("corrupt");
    fs::write(sb.ws.join(".gitter.meta.toml"), "garbage").unwrap();
    for args in [&["dump"][..], &["add", "u", "-N", "x"][..], &["sync"][..]] {
        let o = sb.gitter(args);
        assert!(!o.status.success());
        assert!(err(&o).contains("invalid metafile"));
    }
    assert_eq!(sb.metafile(), "garbage");
}

#[test]
fn meta_reads_legacy_layout() {
    let sb = Sandbox::new("legacy");
    fs::write(
        sb.ws.join(".gitter.meta.toml"),
        "[[repos]]\npath = \"./libs/\"\nname = \"old\"\nurl = \"u\"\n",
    )
    .unwrap();
    let o = sb.gitter(&["list"]);
    assert!(o.status.success());
    assert!(out(&o).contains("libs/") && out(&o).contains("old"));
}

#[test]
fn meta_sync_changes_repository_status_from_missing_to_ok() {
    let sb = Sandbox::new("restore");
    sb.gitter(&["add", &sb.remote, "-p", "libs", "-N", "lib", "-b", "dev"]);

    let o = sb.gitter(&["status"]);
    assert!(!o.status.success());
    assert!(out(&o).contains("missing"));

    let o = sb.gitter(&["sync", "--dry-run"]);
    assert!(o.status.success());
    assert!(!sb.ws.join("libs/lib").exists());

    let o = sb.gitter(&["sync", "-j", "2"]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(sb.ws.join("libs/lib/.git").exists());

    let o = sb.gitter(&["status"]);
    assert!(o.status.success(), "{}", out(&o));
    assert!(out(&o).contains("ok"));

    let o = sb.gitter(&["sync"]);
    assert!(o.status.success());
    assert!(out(&o).contains("already cloned"));
}

#[test]
fn meta_sync_reports_conflicting_directory() {
    let sb = Sandbox::new("conflict");
    sb.gitter(&["add", &sb.remote, "-N", "lib"]);
    fs::create_dir_all(sb.ws.join("lib")).unwrap();
    fs::write(sb.ws.join("lib/file"), "x").unwrap();

    let o = sb.gitter(&["sync"]);
    assert!(!o.status.success());
    assert!(out(&o).contains("not empty"));
    assert!(err(&o).contains("1 failed"));
}

#[test]
fn meta_sync_reports_git_failures() {
    let sb = Sandbox::new("restore-fail");
    let missing_remote = sb.root.join("missing-remote").to_string_lossy().to_string();
    sb.gitter(&["add", &missing_remote, "-N", "lib"]);

    let o = sb.gitter(&["sync"]);
    assert!(!o.status.success());
    assert!(out(&o).contains("clone failed: fatal:"));
    assert!(err(&o).contains("1 failed"));
}

#[test]
fn meta_sync_skips_a_repository_with_a_different_remote() {
    let sb = Sandbox::new("restore-remote");
    sb.gitter(&["add", &sb.remote, "-N", "lib"]);
    let clone = sb.git(&["clone", "-q", &sb.remote, "lib"]);
    assert!(clone.status.success(), "{}", String::from_utf8_lossy(&clone.stderr));
    let update_remote =
        sb.git(&["-C", "lib", "remote", "set-url", "origin", "https://other.invalid/repo.git"]);
    assert!(update_remote.status.success());

    let o = sb.gitter(&["sync"]);
    assert!(!o.status.success());
    assert!(out(&o).contains("remote is https://other.invalid/repo.git"));
    assert!(err(&o).contains("1 wrong-remote"));
}

#[test]
fn meta_status_reports_wrong_branch_dirty_and_wrong_remote() {
    let sb = Sandbox::new("status-states");
    sb.gitter(&["add", &sb.remote, "-N", "lib", "-b", "dev"]);
    let clone = sb.git(&["clone", "-q", &sb.remote, "lib"]);
    assert!(clone.status.success(), "{}", String::from_utf8_lossy(&clone.stderr));

    let wrong_branch = sb.gitter(&["status"]);
    assert!(!wrong_branch.status.success());
    assert!(out(&wrong_branch).contains("wrong-branch"));

    let checkout = sb.git(&["-C", "lib", "checkout", "-q", "-b", "dev", "origin/dev"]);
    assert!(checkout.status.success(), "{}", String::from_utf8_lossy(&checkout.stderr));
    let clean = sb.gitter(&["status"]);
    assert!(clean.status.success(), "{}", out(&clean));
    assert!(out(&clean).contains("ok"));

    fs::write(sb.ws.join("lib/untracked"), "untracked").unwrap();
    let dirty = sb.gitter(&["status"]);
    assert!(dirty.status.success(), "{}", out(&dirty));
    assert!(out(&dirty).contains("dirty"));

    let update_remote =
        sb.git(&["-C", "lib", "remote", "set-url", "origin", "https://other.invalid/repo.git"]);
    assert!(update_remote.status.success());
    let wrong_remote = sb.gitter(&["status"]);
    assert!(!wrong_remote.status.success());
    assert!(out(&wrong_remote).contains("wrong-remote"));
}

#[test]
fn meta_dump_merges_repositories_prunes_missing_entries_and_reports_untracked() {
    let sb = Sandbox::new("save");
    sb.gitter(&["add", &sb.remote, "-N", "lib", "--clone"]);
    sb.gitter(&["add", &sb.remote, "-N", "gone"]);
    // an on-disk repo that is not recorded yet
    git(&sb.ws, &["clone", "-q", &sb.remote, "extra"]);

    let o = sb.gitter(&["status"]);
    assert!(out(&o).contains("untracked"));

    let o = sb.gitter(&["dump", "--prune", "--dry-run"]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(sb.metafile().contains("gone"));

    assert!(sb.gitter(&["dump", "--prune"]).status.success());
    let file = sb.metafile();
    assert!(file.contains("path = \"extra\""));
    assert!(file.contains("path = \"lib\""));
    assert!(!file.contains("gone"));

    assert!(sb.gitter(&["dump"]).status.success());
    assert!(sb.metafile().contains("path = \"extra\""));
}

#[test]
fn meta_commands_write_to_a_custom_metafile_path() {
    let sb = Sandbox::new("file");
    let o = sb.gitter(&["add", &sb.remote, "-N", "lib", "--file", "other.toml"]);
    assert!(o.status.success());
    assert!(sb.ws.join("other.toml").exists());
    assert!(!sb.ws.join(".gitter.meta.toml").exists());
}

#[test]
fn meta_uses_root_file_and_subcommand_file_overrides_it() {
    let sb = Sandbox::new("meta-root-file");
    let o = sb.gitter(&["--file", "root.toml", "add", &sb.remote, "-N", "one"]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(sb.ws.join("root.toml").exists());
    assert!(!sb.ws.join(".gitter.meta.toml").exists());

    let o = sb.gitter(&[
        "--file",
        "root.toml",
        "add",
        &sb.remote,
        "-N",
        "two",
        "--file",
        "override.toml",
    ]);
    assert!(o.status.success(), "{}", err(&o));
    assert!(sb.ws.join("override.toml").exists());

    let root = fs::read_to_string(sb.ws.join("root.toml")).unwrap();
    let override_file = fs::read_to_string(sb.ws.join("override.toml")).unwrap();
    assert!(root.contains("path = \"one\""));
    assert!(!root.contains("path = \"two\""));
    assert!(override_file.contains("path = \"two\""));
}

#[test]
fn meta_dump_keeps_entries_it_does_not_find_unless_replacing() {
    let sb = Sandbox::new("dump-replace");
    sb.gitter(&["add", "u", "-N", "gone"]);
    assert!(sb.git(&["clone", "-q", &sb.remote, "lib"]).status.success());

    for args in [&["dump"][..], &["dump", "--merge"][..]] {
        assert!(sb.gitter(args).status.success());
        assert!(sb.metafile().contains("path = \"gone\""));
        assert!(sb.metafile().contains("path = \"lib\""));
    }

    for flag in ["--prune", "--merge"] {
        let o = sb.gitter(&["dump", "--replace", flag]);
        assert!(!o.status.success());
        assert!(err(&o).contains("cannot be used with"), "{}", err(&o));
    }

    let o = sb.gitter(&["dump", "--replace"]);
    assert_eq!(err(&o), "1 removed\n");
    assert!(!sb.metafile().contains("gone"));

    fs::write(sb.ws.join(".gitter.meta.toml"), "garbage").unwrap();
    assert!(sb.gitter(&["dump", "--replace"]).status.success());
    assert!(sb.metafile().contains("path = \"lib\""));
}

/// Records `bare`, `branch`, `clean`, `dirty`, `gone`, `head`, `other` and `unborn`, each in the
/// state that its name says, and leaves `extra` out.
fn every_state(name: &str) -> Sandbox {
    let sb = Sandbox::new(name);
    let git = |args: &[&str]| {
        let o = sb.git(args);
        assert!(o.status.success(), "{args:?}: {}", err(&o));
    };
    for repo in ["bare", "branch", "clean", "dirty", "gone", "head", "other", "unborn"] {
        assert!(sb.gitter(&["add", &sb.remote, "-N", repo, "-b", "main"]).status.success());
        if repo != "gone" {
            git(&["clone", "-q", &sb.remote, repo]);
        }
    }
    git(&["clone", "-q", &sb.remote, "extra"]);
    git(&["-C", "bare", "remote", "remove", "origin"]);
    git(&["-C", "branch", "checkout", "-q", "dev"]);
    fs::write(sb.ws.join("dirty/new"), "new").unwrap();
    git(&["-C", "head", "checkout", "-q", "--detach"]);
    git(&["-C", "other", "remote", "set-url", "origin", "https://other.invalid/x.git"]);
    git(&["-C", "unborn", "checkout", "-q", "--orphan", "new"]);
    sb
}

#[test]
fn meta_status_json_tells_every_state_apart() {
    use serde_json::{Value, json};

    let sb = every_state("json-states");
    let o = sb.gitter(&["status", "--json"]);
    assert_eq!(o.status.code(), Some(1));
    let states: Vec<Value> = serde_json::from_slice(&o.stdout).unwrap();

    let recorded = |path: &str, status: &str, actual: Value, reason: Value| {
        json!({
            "path": path, "url": sb.remote, "branch": "main",
            "status": status, "actual": actual, "reason": reason,
        })
    };
    let expected = [
        recorded("bare", "wrong-remote", Value::Null, "no-remote".into()),
        recorded("branch", "wrong-branch", "dev".into(), Value::Null),
        recorded("clean", "ok", Value::Null, Value::Null),
        recorded("dirty", "dirty", Value::Null, Value::Null),
        recorded("gone", "missing", Value::Null, Value::Null),
        recorded("head", "wrong-branch", Value::Null, "detached".into()),
        recorded("other", "wrong-remote", "https://other.invalid/x.git".into(), Value::Null),
        recorded("unborn", "wrong-branch", Value::Null, "no-commits".into()),
        json!({
            "path": "extra", "url": null, "branch": null,
            "status": "untracked", "actual": null, "reason": null,
        }),
    ];
    assert_eq!(states, expected);

    // A branch that is named like a reason is a branch.
    assert!(sb.git(&["-C", "head", "checkout", "-q", "-b", "detached"]).status.success());
    let o = sb.gitter(&["status", "--json"]);
    let states: Vec<Value> = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(states[5], recorded("head", "wrong-branch", "detached".into(), Value::Null));
}

#[test]
fn meta_totals_have_a_fixed_order() {
    let sb = every_state("order");
    let totals = "1 ok, 1 dirty, 1 missing, 2 wrong-remote, 3 wrong-branch, 1 untracked\n";
    let o = sb.gitter(&["status"]);
    assert_eq!(err(&o), totals);
    let rows = out(&o);
    for note in ["no remote, expected", "on dev", "HEAD is detached", "no commits yet"] {
        assert_eq!(rows.matches(note).count(), 1, "{note}: {rows}");
    }

    let o = sb.gitter(&["sync", "--dry-run"]);
    let totals = "5 ok, 2 wrong-remote, 1 to clone (dry run, nothing changed)\n";
    assert_eq!(err(&o), totals);

    // `clean` comes after a change that the totals name later.
    fs::write(
        sb.ws.join(".gitter.meta.toml"),
        "version = 1\n[[repos]]\npath = \"a\"\nurl = \"u\"\n[[repos]]\npath = \"clean\"\nurl = \"u\"\n",
    )
    .unwrap();
    let o = sb.gitter(&["dump", "--replace", "--dry-run"]);
    assert!(out(&o).starts_with("remove  ./a "), "{}", out(&o));
    let totals = "6 to add, 1 to update, 1 to remove, 1 to skip (dry run, nothing changed)\n";
    assert_eq!(err(&o), totals);
}

/// The paths in the JSON that `gitter meta` prints.
fn paths(o: &Output) -> Vec<String> {
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&o.stdout).unwrap();
    rows.iter().map(|row| row["path"].as_str().unwrap().to_string()).collect()
}

#[test]
fn meta_status_and_list_follow_the_filter() {
    let sb = every_state("filter");
    for (filter, recorded, untracked) in [
        ("name:clean", &["clean"][..], &[][..]),
        ("name:+e+ && ! name:clean", &["bare", "gone", "head", "other"], &["extra"]),
        ("dirty:", &["dirty"], &[]),
        // What is checked out counts, or the recorded branch if nothing is there.
        ("branch:dev", &["branch"], &[]),
        ("name:gone && branch:main && remote:+remote", &["gone"], &[]),
        ("name:gone && ! dirty:", &["gone"], &[]),
        ("name:extra", &[], &["extra"]),
    ] {
        let both: Vec<_> = recorded.iter().chain(untracked).copied().collect();
        assert_eq!(paths(&sb.gitter(&["status", "--json", "-f", filter])), both, "{filter}");
        assert_eq!(paths(&sb.gitter(&["list", "--json", "-f", filter])), recorded, "{filter}");
    }

    // Problems elsewhere do not count.
    let o = sb.gitter(&["-f", "name:clean"]);
    assert_eq!((out(&o).as_str(), err(&o).as_str()), ("ok            ./clean  main\n", "1 ok\n"));
    assert!(o.status.success());

    let o = sb.gitter(&["-f", "name:gone && active:<7d"]);
    let warning = "warning: gone is not cloned yet, so its age is unknown\n";
    let none = "No repositories match the filter (8 recorded).\n";
    assert_eq!((out(&o), err(&o)), (String::new(), format!("{warning}{none}")));
    let o = sb.gitter(&["list", "-f", "name:nothing"]);
    assert_eq!((out(&o).as_str(), err(&o).as_str()), ("", none));
}

#[test]
fn meta_sync_clones_only_what_matches_the_filter() {
    let sb = Sandbox::new("filter-sync");
    for (name, branch) in [("one", "main"), ("two", "dev"), ("three", "dev")] {
        let o = sb.gitter(&["add", &sb.remote, "-p", "libs", "-N", name, "-b", branch]);
        assert!(o.status.success(), "{}", err(&o));
    }
    let before = sb.metafile();
    let there = |name: &str| sb.ws.join("libs").join(name).exists();

    let o = sb.gitter(&["sync", "-f", "name:nothing"]);
    assert_eq!(err(&o), "No repositories match the filter (3 recorded).\n");
    let o = sb.gitter(&["sync", "-n", "-f", "path:libs/ && name:one"]);
    assert_eq!(err(&o), "1 to clone (dry run, nothing changed)\n");
    assert!(!sb.ws.join("libs").exists());

    let o = sb.gitter(&["sync", "-f", "branch:dev && ! name:three"]);
    assert_eq!(err(&o), "1 cloned\n");
    assert_eq!((there("one"), there("two"), there("three")), (false, true, false));

    let o = sb.gitter(&["sync", "-f", "name:x || oops"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(err(&o).starts_with("error: invalid filter"), "{}", err(&o));
    assert_eq!((there("one"), there("three")), (false, false));
    assert_eq!(sb.metafile(), before);
}

/// A mistake in the command line comes before one in a file, and stops before anything is written.
#[test]
fn a_wrong_filter_is_reported_before_the_metafile_is_read() {
    let sb = Sandbox::new("filter-first");
    let file = sb.ws.join(".gitter.meta.toml");
    fs::write(&file, "nonsense").unwrap();
    for args in [&["status"][..], &["list"], &["sync"], &["dump"], &["label", "x"]] {
        let o = sb.gitter(&[args, &["--filter", "bad:x"]].concat());
        assert_eq!(o.status.code(), Some(2), "{args:?}: {}", err(&o));
        assert!(err(&o).starts_with("error: invalid filter"), "{args:?}: {}", err(&o));
        assert_eq!(fs::read_to_string(&file).unwrap(), "nonsense");
    }
}

#[test]
fn meta_takes_dry_run_before_or_after_the_command() {
    let sb = Sandbox::new("dry-run-place");
    let run = |args: &[&str]| gitter_in(&sb, args);
    // The same result wherever the flag is, and no changes to the workspace.
    let same = |command: &[&str]| {
        let files = || {
            let mut names: Vec<_> =
                fs::read_dir(&sb.ws).unwrap().map(|e| e.unwrap().file_name()).collect();
            names.sort();
            (names, fs::read_to_string(sb.ws.join(".gitter.meta.toml")).ok())
        };
        let before = files();
        let after_command = run(&[&["meta"], command, &["-n"]].concat());
        assert!(err(&after_command).ends_with("(dry run, nothing changed)\n"), "{command:?}");
        for flag in ["-n", "--dry-run"] {
            for before in [[flag, "meta"], ["meta", flag]] {
                let o = run(&[&before, command].concat());
                assert_eq!(o, after_command, "{before:?} {command:?}");
            }
        }
        assert_eq!(run(&[&["-n", "meta"], command, &["-n"]].concat()), after_command);
        assert_eq!(files(), before, "{command:?}");
    };

    same(&["init"]);
    same(&["add", &sb.remote, "-N", "one", "--clone"]);
    assert!(run(&["meta", "add", &sb.remote, "-N", "one"]).status.success());
    same(&["init", "--force"]);
    same(&["sync"]);
    same(&["rm", "one"]);
    assert!(sb.git(&["clone", "-q", &sb.remote, "two"]).status.success());
    same(&["dump", "--replace"]);

    // Commands that change nothing have no dry run.
    for (command, name) in [
        (&["-n", "meta"][..], "meta"),
        (&["-n", "meta", "status"], "meta status"),
        (&["-n", "meta", "ls"], "meta list"),
        (&["-n", "ls"], "list"),
        (&["meta", "-n"], "meta"),
        (&["meta", "-n", "status"], "meta status"),
        (&["meta", "-n", "ls"], "meta list"),
    ] {
        let o = run(command);
        assert_eq!((o.status.code(), out(&o).as_str()), (Some(2), ""), "{command:?}");
        let expected = format!(
            "error: `gitter {name}` does not use --dry-run\n  \
             tip: it only shows something, and changes nothing\n"
        );
        assert_eq!(err(&o), expected, "{command:?}");
    }
    // Only `sync` has jobs too, before the command and after it.
    for args in [&["-n", "-j2", "meta", "sync"][..], &["-j2", "meta", "sync", "-n", "-j3"]] {
        assert!(run(args).status.success(), "{args:?}");
    }
    for (args, name, option, commands) in [
        (&["-j2", "meta"][..], "meta", "jobs", "git, exec, script, meta sync and --fetch"),
        (&["-j2", "meta", "dump"], "meta dump", "jobs", "git, exec, script, meta sync and --fetch"),
        (&["--plain", "meta", "sync"], "meta sync", "plain", "git, exec and script"),
        (&["--fail-fast", "meta", "sync"], "meta sync", "fail-fast", "git, exec and script"),
    ] {
        let o = run(args);
        let expected = format!(
            "error: `gitter {name}` does not use --{option}\n  tip: it is for {commands}\n"
        );
        assert_eq!((o.status.code(), err(&o)), (Some(2), expected), "{args:?}");
    }
    assert!(!sb.ws.join("one").exists());
}

#[test]
fn json_before_the_subcommand_is_for_the_subcommand() {
    let sb = Sandbox::new("json-before");
    assert!(sb.gitter(&["add", &sb.remote, "-N", "one"]).status.success());
    for (args, same) in [
        (&["--json"][..], &["status", "--json"][..]),
        (&["--json", "status"], &["status", "--json"]),
        (&["--json", "ls"], &["list", "--json"]),
    ] {
        let o = sb.gitter(args);
        assert!(out(&o).starts_with("["), "{args:?}: {}", err(&o));
        assert_eq!(o, sb.gitter(same), "{args:?}");
    }
    let before = sb.metafile();
    let o = sb.gitter(&["--json", "rm", "one"]);
    let expected = "error: `gitter meta remove` does not use --json\n  \
                    tip: see `gitter help meta remove`\n";
    assert_eq!((o.status.code(), err(&o).as_str()), (Some(2), expected));
    assert_eq!(sb.metafile(), before);
}

/// Three recorded repositories: `libs/api`, `libs/db` and `web`, of which `web` is not cloned.
fn labeled(name: &str) -> Sandbox {
    let sb = Sandbox::new(name);
    for args in [["--path", "libs", "--name", "api"], ["--path", "libs", "--name", "db"]] {
        assert!(
            sb.gitter(&[&["add", &sb.remote, "--clone"][..], &args].concat())
                .status
                .success()
        );
    }
    assert!(sb.gitter(&["add", &sb.remote, "--name", "web"]).status.success());
    sb
}

fn gitter_in(sb: &Sandbox, args: &[&str]) -> Output {
    gitter_command(&sb.ws).args(args).output().unwrap()
}

#[test]
fn labels_select_repositories() {
    let sb = labeled("labels");
    let o = sb.gitter(&["label", "backend", "libs/api", "web"]);
    assert!(o.status.success(), "{}", err(&o));
    assert_eq!(out(&o), "updated  ./libs/api  -  backend\nupdated  ./web       -  backend\n");
    assert!(sb.gitter(&["label", "team/core", "-f", "path:libs/"]).status.success());
    // Nothing changes if they have it already.
    let before = sb.metafile();
    let o = sb.gitter(&["label", "backend", "web"]);
    assert_eq!((out(&o).as_str(), err(&o).as_str()), ("", "The labels are up to date.\n"));
    assert_eq!(sb.metafile(), before);

    let names = |args: &[&str]| {
        let o =
            gitter_in(&sb, &[&["ls", "-a", "never", "-t", "{_name_} {_labels_}"], args].concat());
        assert!(o.status.success(), "{args:?} {}", err(&o));
        out(&o)
    };
    assert_eq!(names(&[]), "api backend,team/core\ndb team/core\n");
    assert_eq!(names(&["-f", "label:backend"]), "api backend,team/core\n");
    assert_eq!(names(&["-f", "label:team+ && !label:backend"]), "db team/core\n");
    assert_eq!(names(&["-f", "label:"]), names(&[]));
    assert_eq!(names(&["-f", "label:back"]), "");
    let o = gitter_in(&sb, &["--plain", "-f", "label:backend", "exec", "echo", "{_labels_}"]);
    assert_eq!(out(&o), "backend,team/core\n");

    // The commands for the metafile know the labels of what is not cloned.
    let o = sb.gitter(&["list", "-f", "label:backend", "--json"]);
    let list: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(list[0]["labels"], serde_json::json!(["backend", "team/core"]));
    assert_eq!(list[1]["path"], "web");
    let o = sb.gitter(&["status", "-f", "label:backend"]);
    assert!(out(&o).contains("missing") && !out(&o).contains("libs/db"), "{}", out(&o));

    let list: serde_json::Value =
        serde_json::from_slice(&gitter_in(&sb, &["ls", "--json"]).stdout).unwrap();
    assert_eq!(list[1]["labels"], serde_json::json!(["team/core"]));
    let long = out(&gitter_in(&sb, &["ls", "--long", "-f", "name:api"]));
    assert!(long.contains("\n  labels    backend, team/core\n"), "{long}");
}

#[test]
fn metafile_keeps_labels() {
    let sb = labeled("keep-labels");
    // Without labels, versions that do not know them can still read the file.
    assert!(sb.metafile().starts_with("version = 1\n"), "{}", sb.metafile());
    assert!(sb.gitter(&["label", "a", "libs/api", "web", "--dry-run"]).status.success());
    assert!(!sb.metafile().contains("labels ="));
    assert!(sb.gitter(&["label", "a", "libs/api", "web"]).status.success());
    assert!(sb.metafile().starts_with("version = 2\n"), "{}", sb.metafile());

    for args in [&["dump"][..], &["dump", "--prune"], &["dump", "--replace"]] {
        let o = sb.gitter(args);
        assert!(o.status.success(), "{}", err(&o));
        assert!(sb.metafile().contains("labels = [\"a\"]"), "{args:?} {}", sb.metafile());
    }
    let o = sb.gitter(&["unlabel", "a", "api"]);
    assert!(out(&o).ends_with("no labels\n"), "{}", out(&o));
    assert!(sb.metafile().starts_with("version = 1\n"), "{}", sb.metafile());

    assert!(
        sb.gitter(&["add", &sb.remote, "--name", "new", "--label", "b", "--label", "a"])
            .status
            .success()
    );
    assert!(sb.metafile().contains("labels = [\n    \"a\",\n    \"b\",\n]"), "{}", sb.metafile());
}

#[test]
fn labels_need_repositories_or_a_filter() {
    let sb = labeled("label-options");
    let before = sb.metafile();
    for command in ["label", "unlabel"] {
        for (args, expected) in [
            (
                &["a"][..],
                "error: no repositories given\n  tip: name them, or select them with --filter\n",
            ),
            (
                &["a", "web", "-f", "name:web"],
                "error: give either repositories or --filter, not both\n",
            ),
        ] {
            // The options are wrong whether there is a metafile or not.
            for more in [&[][..], &["--file", "none.toml"]] {
                let o = sb.gitter(&[&[command], args, more].concat());
                assert_eq!(o.status.code(), Some(2), "{command} {args:?} {more:?}");
                assert_eq!((out(&o), err(&o)), (String::new(), expected.to_string()));
            }
        }
    }
    assert_eq!(sb.metafile(), before);
}

#[test]
fn labels_must_be_known_and_valid() {
    let sb = labeled("bad-labels");
    let fails = |args: &[&str], text: &str| {
        let o = gitter_in(&sb, args);
        assert!(!o.status.success() && err(&o).contains(text), "{args:?} {}", err(&o));
        assert_eq!(out(&o), "", "{args:?}");
    };
    for label in ["a b", "a,,b", "a, b", "a,", "'a'", "a+", "$(x)", ".a", "", "a:b"] {
        fails(&["meta", "label", label, "web"], "must have only letters");
    }
    assert!(!sb.metafile().contains("labels ="));
    fails(&["meta", "label", "a", "nope"], "nope is not in the metafile");

    // `!label:x` would match everything if the labels were not known.
    fs::write(sb.ws.join(".gitter.meta.toml"), "version = 1\nrepos = 5\n").unwrap();
    fails(&["-f", "!label:x", "exec", "echo", "ran"], "the filter needs the labels");
    let o = gitter_in(&sb, &["ls", "-t", "{_name_} {_labels_}"]);
    assert!(o.status.success() && err(&o).contains("no labels: invalid metafile"), "{}", err(&o));
    fs::remove_file(sb.ws.join(".gitter.meta.toml")).unwrap();
    fails(&["-f", "!label:x", "exec", "echo", "ran"], "no metafile at");
    let o = gitter_in(&sb, &["ls", "--json"]);
    assert_eq!(err(&o), "");

    // `--file` is also where the filter of `meta` looks.
    let other = "version = 2\n[[repos]]\npath = \"libs/api\"\nurl = \"u\"\nlabels = [\"x\"]\n";
    fs::write(sb.ws.join("other.toml"), other).unwrap();
    let o = sb.gitter(&["--file", "other.toml", "dump", "-f", "label:x", "--dry-run"]);
    assert_eq!(out(&o).lines().count(), 1, "{} {}", out(&o), err(&o));
}

#[test]
fn recorded_repositories_can_be_named_by_absolute_path() {
    let sb = labeled("absolute");
    let ws = sb.ws.to_str().unwrap();
    let real = sb.ws.canonicalize().unwrap();
    let real = real.to_str().unwrap();
    // `web` is not there, and the path of the workspace may lead through a symbolic link.
    for path in [format!("{ws}/libs/api/"), format!("{real}/libs/db"), format!("{ws}/web")] {
        let o = sb.gitter(&["label", "a", &path]);
        assert!(o.status.success() && err(&o) == "1 updated\n", "{path}: {}", err(&o));
    }
    // Also from somewhere else.
    let elsewhere = gitter_command(&sb.root)
        .args(["-C", ws, "meta", "unlabel", "a", &format!("{ws}/libs/api")])
        .output()
        .unwrap();
    assert_eq!(err(&elsewhere), "1 updated\n");

    let before = sb.metafile();
    for (path, expected) in [
        (ws.to_string(), "is the workspace itself"),
        (sb.remote.clone(), "is not in the workspace"),
        // Not `libs/api`, which only has the same name.
        (format!("{ws}/api"), "is not in the metafile"),
    ] {
        for command in [&["label", "b"][..], &["remove"]] {
            let o = sb.gitter(&[command, &[&path]].concat());
            assert_eq!(o.status.code(), Some(1), "{path}");
            assert!(err(&o).contains(expected), "{path}: {}", err(&o));
        }
    }
    assert_eq!(sb.metafile(), before);
    assert!(sb.gitter(&["remove", &format!("{ws}/libs/db")]).status.success());
    assert!(!sb.metafile().contains("libs/db"));
}

#[test]
fn several_labels_are_separated_by_commas() {
    let sb = labeled("commas");
    let label = |args: &[&str]| {
        let o = sb.gitter(args);
        assert!(o.status.success(), "{args:?}: {}", err(&o));
        (out(&o).split_whitespace().last().unwrap_or("").to_string(), err(&o))
    };
    assert_eq!(label(&["label", "b,a,b", "web"]), ("a,b".into(), "1 updated\n".into()));
    // Only what is new is added.
    assert_eq!(label(&["label", "b,c", "web"]).0, "a,b,c");
    assert_eq!(label(&["label", "a,c", "web"]), ("".into(), "The labels are up to date.\n".into()));
    assert_eq!(label(&["unlabel", "a,c,x", "web"]).0, "b");
    // The next word is a repository, also after a comma-separated list.
    assert_eq!(label(&["label", "x,y", "api", "db"]).1, "2 updated\n");
    label(&["add", &sb.remote, "--name", "new", "--label", "p,q", "--label", "r"]);
    assert!(out(&sb.gitter(&["list", "-f", "label:p && label:r"])).ends_with("  p q r\n"));
    // If one is not valid, none is added.
    let before = sb.metafile();
    assert_eq!(sb.gitter(&["label", "ok,not ok", "web"]).status.code(), Some(1));
    assert_eq!(sb.metafile(), before);
}

#[test]
fn labels_line_up_in_the_list() {
    let sb = Sandbox::new("list-labels");
    let entry = |path: &str, url: &str, labels: &str| {
        format!("[[repos]]\npath = \"{path}\"\nurl = \"{url}\"\nlabels = [{labels}]\n")
    };
    let write = |labels: &str| {
        let repos = entry("a", "https://x.y/a", labels) + &entry("long", "https://x.y/long", "");
        fs::write(sb.ws.join(".gitter.meta.toml"), format!("version = 2\n{repos}")).unwrap();
    };
    write("\"one\", \"two\"");
    assert_eq!(
        out(&sb.gitter(&["list"])),
        "./a     -  https://x.y/a     one two\n./long  -  https://x.y/long  -\n"
    );
    assert_eq!(
        out(&sb.gitter(&["list", "--align", "never"])),
        "./a  -  https://x.y/a  one two\n./long  -  https://x.y/long  -\n"
    );
    // Without labels, there is no column for them.
    write("");
    assert_eq!(
        out(&sb.gitter(&["list"])),
        "./a     -  https://x.y/a\n./long  -  https://x.y/long\n"
    );
}

/// `gitter meta` with a list on standard input.
fn add_list(sb: &Sandbox, args: &[&str], list: &[u8]) -> Output {
    let input = sb.root.join("list");
    fs::write(&input, list).unwrap();
    let mut command = gitter_command(&sb.ws);
    command.args(["meta", "add", "-"]).args(args);
    command.stdin(fs::File::open(input).unwrap()).output().unwrap()
}

#[test]
fn meta_add_reads_a_list() {
    let sb = Sandbox::new("list");
    let list = "\u{feff}# all of them\r\nhttps://x.y/api.git\r\n\n  git@x.y:team/web apps/my web  \n\
                https://x.y/db\tdata/db";
    let o = add_list(&sb, &["--label", "team", "--dry-run"], list.as_bytes());
    assert!(o.status.success() && !sb.ws.join(".gitter.meta.toml").exists(), "{}", err(&o));
    assert_eq!(err(&o), "3 to add (dry run, nothing changed)\n");

    let o = add_list(&sb, &["--label", "team", "-p", "libs", "-b", "main"], list.as_bytes());
    assert_eq!((o.status.code(), err(&o).as_str()), (Some(0), "3 added\n"));
    let recorded: serde_json::Value =
        serde_json::from_slice(&sb.gitter(&["list", "--json"]).stdout).unwrap();
    let entry = |path: &str, url: &str| {
        serde_json::json!({
            "path": path, "url": url, "branch": "main", "labels": ["team"], "clone": null,
        })
    };
    let expected = [
        entry("libs/api", "https://x.y/api.git"),
        entry("libs/apps/my web", "git@x.y:team/web"),
        entry("libs/data/db", "https://x.y/db"),
    ];
    assert_eq!(recorded, serde_json::json!(expected));

    // A list can be read again, and then adds only what is new.
    let longer = format!("{list}\nhttps://x.y/new\nhttps://x.y/new\nhttps://x.y/db other");
    let o = add_list(&sb, &["-p", "libs"], longer.as_bytes());
    assert_eq!(out(&o).lines().count(), 2, "{}", out(&o));
    let warning = "warning: libs/data/db already records the same url\n";
    assert_eq!(err(&o), format!("{warning}4 ok, 2 added\n"));
    let before = sb.metafile();
    assert_eq!(err(&add_list(&sb, &["-p", "libs"], list.as_bytes())), "3 ok\n");
    assert_eq!(sb.metafile(), before);
}

#[test]
fn meta_add_records_nothing_from_a_list_with_mistakes() {
    let sb = Sandbox::new("list-wrong");
    assert!(sb.gitter(&["add", "https://x.y/web"]).status.success());
    let before = sb.metafile();
    let list =
        b"https://x.y/ok\nhttps://x.y/a ../a\n\n/\nhttps://z/web\nhttps://x.y/\xff\nu x\x1b[2J\n";
    let o = add_list(&sb, &[], list);
    assert_eq!((o.status.code(), out(&o).as_str()), (Some(1), ""));
    let expected = "\
error: nothing was added, as the list has mistakes
  line 2: path \"../a\" must stay inside the workspace
  line 4: the url has no repository name
  line 5: web already exists in the metafile, with https://x.y/web
  line 6: it is not valid UTF-8
  line 7: it has control characters
";
    assert_eq!(err(&o), expected);
    assert_eq!(sb.metafile(), before);

    // Only the last two are wrong whatever the list has.
    for (args, list, status, problem) in [
        (&[][..], "\n# nothing\n", 1, "the list is empty"),
        (&["--name", "x"], "u", 2, "--name is for one repository"),
        (&["--clone"], "u", 2, "--clone is for one repository"),
    ] {
        let o = add_list(&sb, args, list.as_bytes());
        assert_eq!(o.status.code(), Some(status), "{args:?}");
        assert!(err(&o).starts_with(&format!("error: {problem}\n  tip: ")), "{}", err(&o));
    }
    assert_eq!(sb.metafile(), before);
}

/// A remote with three commits, two old contents of `file` and the branch `dev`, and its address:
/// git makes no smaller clone from a path.
fn with_history(name: &str) -> (Sandbox, String) {
    let sb = Sandbox::new(name);
    let remote = PathBuf::from(&sb.remote);
    git(&remote, &["config", "uploadpack.allowFilter", "true"]);
    for text in ["one", "two", "three"] {
        fs::write(remote.join("file"), text).unwrap();
        git(&remote, &["add", "file"]);
        git(&remote, &["commit", "-q", "-m", text]);
    }
    let url = format!("file://{}", sb.remote);
    (sb, url)
}

/// How many contents of files a clone lacks, and how many commits it has.
fn left_out(sb: &Sandbox, repo: &str) -> (usize, String) {
    let dir = sb.ws.join(repo);
    let objects = git(&dir, &["rev-list", "--objects", "--all", "--missing=print"]);
    let missing = objects.lines().filter(|line| line.starts_with('?')).count();
    (missing, git(&dir, &["rev-list", "--count", "HEAD"]))
}

#[test]
fn meta_sync_makes_smaller_clones() {
    let (sb, url) = with_history("smaller");
    let entry =
        |path: &str, more: &str| format!("[[repos]]\npath = \"{path}\"\nurl = \"{url}\"\n{more}\n");
    let entries = [
        entry("blobless", "clone = \"blobless\""),
        entry("full", ""),
        entry("shallow", "branch = \"dev\"\nclone = \"shallow\""),
    ];
    let metafile = format!("version = 3\n{}", entries.concat());
    let clones = |args: &[&str]| {
        for repo in ["blobless", "full", "shallow"] {
            let _ = fs::remove_dir_all(sb.ws.join(repo));
        }
        fs::write(sb.ws.join(".gitter.meta.toml"), &metafile).unwrap();
        let o = sb.gitter(&[&["sync"], args].concat());
        assert!(o.status.success(), "{args:?}: {}{}", out(&o), err(&o));
        // Also with the recorded branch, which is not the default one.
        assert_eq!(git(&sb.ws.join("shallow"), &["branch", "--show-current"]), "dev");
        ["blobless", "full"].map(|repo| left_out(&sb, repo))
    };
    let all = || (0, "4".to_string());
    assert_eq!(clones(&[]), [(2, "4".to_string()), all()]);
    assert_eq!(left_out(&sb, "shallow"), (0, "1".to_string()));
    // The other branches are there too, also for later fetches.
    git(&sb.ws.join("shallow"), &["rev-parse", "--verify", "-q", "origin/main"]);

    // Options are for all, and win over the metafile.
    assert_eq!(clones(&["--depth", "2"]), [(0, "2".to_string()), (0, "2".to_string())]);
    assert_eq!(clones(&["--filter-blobs"]), [(2, "4".to_string()), (2, "4".to_string())]);
    let o = sb.gitter(&["sync", "--depth", "0"]);
    assert_eq!(o.status.code(), Some(2), "{}", err(&o));

    // Everything can be read, also with the mark that older versions of git set.
    let blobless = sb.ws.join("blobless");
    git(&blobless, &["config", "extensions.partialClone", "origin"]);
    fs::write(blobless.join("file"), "changed").unwrap();
    let shown = gitter_in(&sb, &["ls", "-f", "name:blobless", "-t", "{_name_} {_dirty_}"]);
    assert_eq!(out(&shown), "blobless dirty\n");
    assert!(gitter_in(&sb, &["ls", "--long"]).status.success());
    assert!(out(&gitter_in(&sb, &["meta"])).contains("dirty"), "{}", err(&shown));
}

#[test]
fn metafile_keeps_how_to_clone() {
    let (sb, url) = with_history("clone-kept");
    let file = sb.ws.join(".gitter.meta.toml");
    let entry = |word: &str| {
        format!("version = 3\n\n[[repos]]\npath = \"api\"\nurl = \"{url}\"\nclone = \"{word}\"\n")
    };
    fs::write(&file, entry("blobless")).unwrap();
    assert!(sb.gitter(&["sync"]).status.success());
    for args in [&["dump"][..], &["dump", "--replace"], &["label", "x", "api"], &["add", "u"]] {
        assert!(sb.gitter(args).status.success(), "{args:?}");
        let text = sb.metafile();
        assert!(text.starts_with("version = 3\n"), "{args:?}: {text}");
        assert!(text.contains("clone = \"blobless\"\n"), "{args:?}: {text}");
    }
    let list = out(&sb.gitter(&["list", "--json", "-f", "name:api"]));
    assert!(list.contains("\"clone\": \"blobless\""), "{list}");
    // Older versions can read the file again once nothing needs the new one.
    assert!(sb.gitter(&["remove", "api"]).status.success());
    assert!(sb.metafile().starts_with("version = 1\n"), "{}", sb.metafile());
}

#[test]
#[cfg(unix)]
fn sync_says_that_git_cannot_be_started() {
    let root = temp_dir("meta-no-git");
    let metafile = "version = 1\n[[repos]]\npath = \"a\"\nurl = \"x\"\n";
    fs::write(root.join(".gitter.meta.toml"), metafile).unwrap();
    let o = gitter_command(&root).args(["meta", "sync"]).env("PATH", "").output().unwrap();
    let expected =
        "failed        ./a  -  clone failed: cannot run git: No such file or directory\n";
    assert_eq!((o.status.code(), out(&o).as_str()), (Some(1), expected));
    fs::remove_dir_all(root).unwrap();
}

/// How `gitter` replaces the metafile.
#[cfg(unix)]
mod replacing {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::Path;
    use std::process::Command;

    const OLD: &str =
        "version = 1\n\n[[repos]]\npath = \"old\"\nurl = \"https://example.com/old.git\"\n";

    fn mode(file: &Path) -> u32 {
        fs::metadata(file).unwrap().permissions().mode() & 0o777
    }

    fn set_mode(file: &Path, mode: u32) {
        fs::set_permissions(file, fs::Permissions::from_mode(mode)).unwrap();
    }

    /// The names of all files in the workspace.
    fn files(sb: &Sandbox) -> Vec<String> {
        let names = fs::read_dir(&sb.ws).unwrap();
        let mut names: Vec<_> =
            names.map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }

    #[test]
    fn permissions_stay_and_nothing_else_is_left() {
        let sb = Sandbox::new("mode");
        let file = sb.ws.join(".gitter.meta.toml");
        for permissions in [0o600, 0o664] {
            fs::write(&file, OLD).unwrap();
            set_mode(&file, permissions);
            assert!(sb.gitter(&["label", "team", "old"]).status.success());
            assert!(sb.metafile().contains("team"));
            assert_eq!(mode(&file), permissions);
            assert_eq!(files(&sb), [".gitter.meta.toml"]);
        }
    }

    #[test]
    fn a_link_stays_and_its_target_is_replaced() {
        let sb = Sandbox::new("link");
        fs::create_dir(sb.root.join("shared")).unwrap();
        let target = sb.root.join("shared/team.toml");
        let link = sb.ws.join(".gitter.meta.toml");
        symlink("../shared/team.toml", &link).unwrap();
        // Also if the target does not exist yet.
        assert!(sb.gitter(&["add", "https://example.com/old.git"]).status.success());
        assert!(fs::read_to_string(&target).unwrap().contains("old.git"));
        assert!(sb.gitter(&["label", "team", "old"]).status.success());
        assert!(link.is_symlink());
        assert!(fs::read_to_string(&target).unwrap().contains("team"));
        assert_eq!(fs::read_dir(sb.root.join("shared")).unwrap().count(), 1);
    }

    #[test]
    fn the_old_file_is_unchanged_if_the_new_one_cannot_be_written() {
        let sb = Sandbox::new("full");
        let file = sb.ws.join(".gitter.meta.toml");
        fs::write(&file, OLD).unwrap();
        // As on a full disk: it can create files, but write nothing into them.
        let shell = "trap '' XFSZ; ulimit -f 0; exec \"$@\"";
        let gitter = gitter_command(&sb.ws);
        let mut limited = Command::new("bash");
        limited
            .args(["-c", shell, "bash"])
            .arg(gitter.get_program())
            .args(gitter.get_args());
        for (name, value) in gitter.get_envs() {
            match value {
                Some(value) => limited.env(name, value),
                None => limited.env_remove(name),
            };
        }
        let o = limited
            .current_dir(&sb.ws)
            .args(["meta", "label", "team", "old"])
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(1));
        assert!(
            err(&o).starts_with("error: cannot write metafile .gitter.meta.toml: "),
            "{}",
            err(&o)
        );
        assert_eq!((sb.metafile().as_str(), files(&sb).len()), (OLD, 1));
    }

    #[test]
    fn a_read_only_file_is_not_replaced() {
        let sb = Sandbox::new("read-only");
        let file = sb.ws.join(".gitter.meta.toml");
        fs::write(&file, OLD).unwrap();
        set_mode(&file, 0o444);
        if fs::OpenOptions::new().write(true).open(&file).is_ok() {
            return; // `root` can write to it.
        }
        let o = sb.gitter(&["label", "team", "old"]);
        assert_eq!(o.status.code(), Some(1));
        assert!(err(&o).contains("Permission denied"), "{}", err(&o));
        assert_eq!((sb.metafile().as_str(), files(&sb).len()), (OLD, 1));
    }

    #[test]
    fn what_is_not_a_normal_file_is_not_replaced() {
        let sb = Sandbox::new("device");
        let o = sb.gitter(&["dump", "--file", "/dev/stdout", "--replace"]);
        assert!(o.status.success(), "{}", err(&o));
        assert!(out(&o).contains("version = 1"), "{}", out(&o));
    }
}

/// Clones of the same repository with one address each, and a metafile with `https://new.invalid/`.
fn moved(name: &str, clones: &[(&str, &str)]) -> Sandbox {
    let sb = Sandbox::new(name);
    for (repo, url) in clones {
        git(&sb.ws, &["clone", "-q", &sb.remote, repo]);
        git(&sb.ws.join(repo), &["remote", "set-url", "origin", url]);
        sb.gitter(&["add", &format!("https://new.invalid/{repo}.git"), "-N", repo]);
    }
    sb
}

fn url(sb: &Sandbox, repo: &str) -> String {
    git(&sb.ws.join(repo), &["config", "remote.origin.url"])
}

#[test]
fn meta_sync_updates_addresses_only_if_asked_to() {
    let old = "https://old.invalid/a.git";
    let same = "https://user:secret@new.invalid/b";
    let sb = moved("update-urls", &[("a", old), ("b", same), ("c", "https://old.invalid/c.git")]);
    let row = |mark: &str, repo: &str| {
        format!(
            "{mark}  ./{repo}  -  https://old.invalid/{repo}.git -> https://new.invalid/{repo}.git\n"
        )
    };

    let o = sb.gitter(&["sync", "--align", "never"]);
    assert_eq!((o.status.code(), url(&sb, "a").as_str()), (Some(1), old));
    let update = ["sync", "--update-urls", "--align", "never"];
    let o = sb.gitter(&[&update[..], &["--dry-run"]].concat());
    let ok = "ok  ./b  -  already cloned\n";
    assert_eq!(out(&o), format!("{}{ok}{}", row("update", "a"), row("update", "c")));
    assert_eq!((o.status.code(), url(&sb, "a").as_str()), (Some(0), old));

    // Only what the filter matches.
    let o = sb.gitter(&[&update[..], &["-f", "name:a"]].concat());
    assert_eq!((o.status.code(), out(&o)), (Some(0), row("updated", "a")));
    assert_eq!(err(&o), "1 updated\n");
    assert_eq!(url(&sb, "a"), "https://new.invalid/a.git");
    assert_eq!(url(&sb, "c"), "https://old.invalid/c.git");

    // One that differs only in the password stays, and the rest is ok after that.
    assert_eq!(sb.gitter(&update).status.code(), Some(0));
    assert_eq!(url(&sb, "b"), same);
    assert_eq!(err(&sb.gitter(&update)), "3 ok\n");
    assert_eq!(sb.gitter(&["status"]).status.code(), Some(0));
}

#[test]
fn meta_sync_updates_only_the_address_that_it_compares() {
    let old = "https://old.invalid/x.git";
    let sb =
        moved("update-urls-other", &[("push", old), ("two", old), ("none", old), ("locked", old)]);
    let push = "https://user:secret@push.invalid/x.git";
    git(&sb.ws.join("push"), &["remote", "set-url", "--push", "origin", push]);
    git(&sb.ws.join("two"), &["remote", "add", "upstream", "https://up.invalid/x.git"]);
    git(&sb.ws.join("none"), &["remote", "remove", "origin"]);
    fs::write(sb.ws.join("locked/.git/config.lock"), "").unwrap();

    let o = sb.gitter(&["sync", "--update-urls"]);
    let line = |repo: &str| {
        let out = out(&o);
        out.lines()
            .find(|line| line.contains(&format!("./{repo} ")))
            .unwrap()
            .to_string()
    };
    assert!(line("push").ends_with("push.git, still pushes to https://push.invalid/x.git"));
    assert!(line("two").starts_with("updated"));
    assert!(line("none").starts_with("wrong-remote") && line("none").contains("no remote"));
    assert!(line("locked").starts_with("failed"), "{}", line("locked"));
    assert!(o.status.code() == Some(1) && !out(&o).contains("secret"), "{}", out(&o));
    assert_eq!(url(&sb, "locked"), old);
    let two = sb.ws.join("two");
    assert_eq!(git(&two, &["config", "remote.upstream.url"]), "https://up.invalid/x.git");
    assert_eq!(git(&sb.ws.join("push"), &["config", "remote.origin.pushurl"]), push);
}

/// Git then uses another address than the one in the configuration.
#[test]
fn meta_accepts_an_address_that_git_replaces() {
    let sb = moved("instead-of", &[("a", "https://new.invalid/a.git")]);
    let key = "url.https://mirror.invalid/.insteadOf";
    git(&sb.ws.join("a"), &["config", key, "https://new.invalid/"]);
    for args in [&["status"][..], &["sync"], &["sync", "--update-urls"]] {
        let o = sb.gitter(args);
        assert_eq!(
            (o.status.code(), err(&o).as_str()),
            (Some(0), "1 ok\n"),
            "{args:?} {}",
            out(&o)
        );
    }
    // The other one is right too, as `meta dump` records it.
    let meta = sb.metafile().replace("new.invalid", "mirror.invalid");
    fs::write(sb.ws.join(".gitter.meta.toml"), meta).unwrap();
    assert_eq!(sb.gitter(&["status"]).status.code(), Some(0));
}
