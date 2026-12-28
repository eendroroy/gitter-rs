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
fn json_has_exact_time_and_size() {
    let root = workspace("exact");
    git(&root, &["init", "-q", "unborn"]);
    let mut commit = Command::new("git");
    commit.arg("-C").arg(root.join("work")).args(["-c", "commit.gpgsign=false"]);
    commit.args(["commit", "-q", "--allow-empty", "-m", "dated"]);
    commit.env("GIT_COMMITTER_DATE", "1700000000 +0530");
    assert!(commit.status().unwrap().success());

    let o = gitter(&root, &["-s", "{_name_}", "ls", "--json"]);
    let list: Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(list[1]["name"], "unborn");
    assert_eq!(list[1]["commit"]["timestamp"], Value::Null);
    assert_eq!(list[2]["commit"]["timestamp"], 1_700_000_000);
    assert!(list[2]["commit"]["time"].is_string());

    for repo in list.as_array().unwrap() {
        let kilobytes = repo["size"].as_str().unwrap().strip_suffix('K').unwrap();
        let bytes = kilobytes.parse::<f64>().unwrap() * 1024.0;
        assert_eq!(repo["size_bytes"].as_f64(), Some(bytes), "{repo}");
    }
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
        assert!(String::from_utf8_lossy(&o.stderr).contains("cannot read script"), "{args:?}");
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
    assert!(String::from_utf8_lossy(&o.stdout).contains("HEAD is detached"));
    assert!(!o.status.success());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn meta_status_says_detached_only_for_a_detached_head() {
    let root = workspace("notdetached");
    let work = root.join("work");
    git(&work, &["checkout", "-q", "-b", "recorded"]);
    assert!(gitter(&root, &["-f", "name:work", "meta", "dump"]).status.success());
    let status = || {
        let o = gitter(&root, &["-f", "name:work", "meta"]);
        assert!(!o.status.success());
        String::from_utf8_lossy(&o.stdout).into_owned()
    };

    git(&work, &["checkout", "-q", "-b", "detached"]);
    let rows = status();
    assert!(rows.contains("on detached") && !rows.contains("HEAD is"), "{rows}");

    git(&work, &["checkout", "-q", "--orphan", "unborn"]);
    let rows = status();
    assert!(rows.contains("no commits yet") && !rows.contains("HEAD is"), "{rows}");
    fs::remove_dir_all(root).unwrap();
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn exec_passes_flags_after_the_program_to_it() {
    let root = workspace("exec");
    for (args, expected) in [
        (&["exec", "echo", "-n", "hi"][..], "hihi"),
        (&["exec", "echo", "--dry-run", "-c", "x"], "--dry-run -c x\n--dry-run -c x\n"),
        (&["exec", "echo", "{_branch:n_}", "-q"], "main -q\nmain -q\n"),
        // A `--` next to the program is gitter's, unless another one came first.
        (&["exec", "echo", "--", "-n", "hi"], "hihi"),
        (&["exec", "--", "echo", "-n", "hi"], "hihi"),
        (&["exec", "--", "printf", "--", "%s", "hi"], "hihi"),
        (&["exec", "--", "echo", "--", "hi"], "-- hi\n-- hi\n"),
        (&["exec", "echo", "a", "--", "b"], "a -- b\na -- b\n"),
    ] {
        let o = gitter(&root, &[&["-i", "never", "-c", "never"][..], args].concat());
        assert_eq!(stdout(&o), expected, "{args:?}");
    }
    let o = gitter(&root, &["-i", "never", "exec", "-n", "echo", "-n", "hi"]);
    assert_eq!(stdout(&o), "$ echo -n hi\n$ echo -n hi\n");
    assert!(!gitter(&root, &["exec", "--unknown", "echo"]).status.success());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn filter_quotes_can_cover_part_of_a_value() {
    let root = workspace("parts");
    for repo in ["my dir/sub", "work+", "work+more"] {
        fs::create_dir_all(root.join(repo)).unwrap();
        git(&root.join(repo), &["init", "-q"]);
    }
    for (filter, expected) in [
        ("path:\"my dir\"/", &["sub"][..]),
        ("!path:\"my dir\"/", &["plain", "work", "work+", "work+more"]),
        ("path:+\"y d\"+", &["sub"]),
        // A quoted `+` is text, an unquoted one a wildcard.
        ("name:\"work+\"", &["work+"]),
        ("name:\"work+\"+", &["work+", "work+more"]),
        ("name:+\"+\"", &["work+"]),
        ("name:+\"k+\"+", &["work+", "work+more"]),
        ("name:work+", &["work", "work+", "work+more"]),
    ] {
        assert_eq!(names(&root, filter), expected, "{filter}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn every_remote_is_considered() {
    let root = workspace("remotes");
    let work = root.join("work");
    git(&work, &["remote", "add", "backup", "https://backup.example/work.git"]);
    for filter in ["remote:+backup.example+", "remote:+example.com/team+"] {
        assert_eq!(names(&root, filter), ["work"], "{filter}");
    }
    assert_eq!(names(&root, "!remote:+example.com/team+"), ["plain"]);
    assert_eq!(names(&root, "remote:"), ["plain"]);

    // git accepts this section but cannot look the remote up.
    git(&work, &["config", "remote.a..b.url", "https://bad.example/x.git"]);
    let o = gitter(&root, &["-s", "{_name_}", "ls", "--json"]);
    let list: Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(list[1]["remote"]["name"], "backup");
    let urls: Vec<_> = list[1]["remotes"].as_array().unwrap().iter().collect();
    assert_eq!(urls.len(), 2);
    assert_eq!(urls[1]["fetch_url"], "https://example.com/team/work.git");
    assert_eq!(list[0]["remotes"].as_array().unwrap().len(), 0);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn json_path_leads_from_the_workspace_to_the_repository() {
    let root = workspace("path");
    for (dir, expected) in [(root.clone(), "work"), (root.join("work"), ".")] {
        let o = gitter(&dir, &["-f", "name:work", "ls", "--json"]);
        let list: Value = serde_json::from_slice(&o.stdout).unwrap();
        assert_eq!(list[0]["path"], expected);
        assert_eq!(list[0]["name"], "work");
        assert!(dir.join(expected).join(".git").exists());
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
#[cfg(unix)]
fn script_can_be_read_from_a_pipe() {
    let root = workspace("pipe");
    for flags in ["", "-P"] {
        let o = Command::new("bash")
            .arg("-c")
            .arg("\"$0\" -C \"$1\" -i never -c never -f name:work script -S bash $2 <(echo 'echo ran')")
            .arg(Command::cargo_bin("gitter").unwrap().get_program())
            .arg(&root)
            .arg(flags)
            .output()
            .unwrap();
        assert_eq!(stdout(&o), "ran\n", "{flags}");
    }
    // A directory is still reported before any repository is visited.
    let o = gitter(&root, &["script", "-S", "bash", root.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("cannot read script"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn checking_for_changes_does_not_write_to_the_repository() {
    let root = workspace("readonly");
    let work = root.join("work");
    fs::write(work.join("file"), "text").unwrap();
    git(&work, &["add", "file"]);
    git(&work, &["commit", "-q", "-m", "file"]);

    // Same content but a new time, which git may record in the index when it looks at the file.
    let file = fs::File::options().write(true).open(work.join("file")).unwrap();
    file.set_modified(
        std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000),
    )
    .unwrap();
    let index = fs::read(work.join(".git/index")).unwrap();

    let o = gitter(&root, &["-f", "name:work", "ls", "--json"]);
    let list: Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(list[0]["dirty"], false);
    assert!(fs::read(work.join(".git/index")).unwrap() == index, "the index was rewritten");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn script_runs_in_the_default_shell_unless_one_is_given() {
    let root = workspace("shell");
    let script = root.join("s.sh");
    fs::write(&script, "").unwrap();
    // A dry run does not need the shell to be installed.
    let shell = |default: Option<&str>, args: &[&str]| {
        let mut command = Command::cargo_bin("gitter").unwrap();
        command.env_remove("SHELL").envs(default.map(|shell| ("SHELL", shell)));
        command
            .arg("-C")
            .arg(&root)
            .args(["-i", "never", "-f", "name:work", "script", "-n"]);
        let o = command.args(args).arg(&script).output().unwrap();
        stdout(&o).split(' ').nth(1).unwrap_or_default().to_string()
    };
    assert_eq!(shell(Some("/bin/zsh"), &[]), "zsh");
    assert_eq!(shell(Some("/opt/bin/fish"), &["-P"]), "fish");
    assert_eq!(shell(Some("/bin/zsh"), &["--shell", "elvish"]), "elvish");
    assert_eq!(shell(None, &[]), "bash");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_failing_command_runs_everywhere_and_exits_with_1() {
    let root = workspace("status");
    let script = root.join("s.sh");
    // Only `work` has the branch `base`, so the command fails in `plain` alone.
    let check = "git rev-parse -q --verify refs/heads/base";
    fs::write(&script, format!("{check}\n")).unwrap();
    let script = script.to_str().unwrap();

    for args in [
        &["rev-parse", "-q", "--verify", "refs/heads/base"][..],
        &["git", "rev-parse", "-q", "--verify", "refs/heads/base"],
        &["exec", "git", "rev-parse", "-q", "--verify", "refs/heads/base"],
        &["bash", check],
        &["script", "--shell", "bash", script],
        &["script", "--shell", "bash", "-P", script],
    ] {
        // `plain` runs first, so the hash shows that `work` still ran after the failure.
        let o =
            gitter(&root, &[&["-i", "never", "-c", "never", "-s", "{_name_}"][..], args].concat());
        let err = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(1), "{args:?}: {err}");
        assert_eq!(stdout(&o).lines().count(), 1, "{args:?}");
        assert!(err.contains("failed  ./plain  exit "), "{args:?}: {err}");
        assert!(err.ends_with("\n1 ok, 1 failed\n"), "{args:?}: {err}");

        let o = gitter(&root, &[&["-f", "name:work"][..], args].concat());
        assert_eq!(o.status.code(), Some(0), "{args:?}");
        let o = gitter(&root, &[&["-n"][..], args].concat());
        assert_eq!(o.status.code(), Some(0), "{args:?}");
    }

    // The status of the command itself is reported, not used as the exit status.
    let o = gitter(&root, &["bash", "exit 3"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).ends_with(" 3\n2 failed\n"));

    let o = gitter(&root, &["exec", "gitter-no-such-program"]);
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(err.matches("  not started: ").count(), 2, "{err}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn finds_work_that_is_on_no_remote() {
    let root = workspace("unpushed");
    git(&root, &["init", "-q", "--bare", "-b", "main", "up.git"]);
    // `work` has two commits, and both repositories have no remote-tracking branch yet.
    assert_eq!(names(&root, "unpushed:2"), ["work"]);
    assert_eq!(names(&root, "unpushed:"), ["plain", "work"]);

    let plain = root.join("plain");
    git(&plain, &["remote", "add", "origin", "../up.git"]);
    git(&plain, &["push", "-q", "-u", "origin", "main"]);
    assert_eq!(names(&root, "unpushed:"), ["work"]);
    assert_eq!(names(&root, "upstream:origin/main"), ["plain"]);
    assert_eq!(names(&root, "upstream:"), ["plain", "work"]); // that of `work` is a local branch
    assert!(names(&root, "upstream:gone").is_empty());

    // A commit on a branch that was never pushed, also if another branch is checked out.
    git(&plain, &["switch", "-q", "-c", "local"]);
    git(&plain, &["commit", "-q", "--allow-empty", "-m", "only here"]);
    assert_eq!(names(&root, "ahead:"), ["work"]);
    assert_eq!(names(&root, "unpushed:1"), ["plain"]);
    assert_eq!(names(&root, "!upstream: && !bare:"), ["plain"]);
    git(&plain, &["switch", "-q", "main"]);
    assert_eq!(names(&root, "unpushed:1"), ["plain"]);
    // Without a branch.
    git(&plain, &["switch", "-q", "--detach", "local"]);
    git(&plain, &["commit", "-q", "--allow-empty", "-m", "on no branch"]);
    assert_eq!(names(&root, "unpushed:2 && name:plain"), ["plain"]);

    // The upstream was deleted.
    git(&plain, &["switch", "-q", "local"]);
    git(&plain, &["push", "-q", "-u", "origin", "local"]);
    git(&plain, &["push", "-q", "origin", ":local"]);
    git(&plain, &["fetch", "-q", "--prune"]);
    assert_eq!(names(&root, "upstream:gone"), ["plain"]);
    assert_eq!(names(&root, "upstream:"), ["work"]);

    // A mirror has nothing to push, and a repository without commits neither.
    assert!(names(&root, "bare: && (unpushed: || unpushed:0)").is_empty());
    git(&root, &["init", "-q", "-b", "main", "empty"]);
    assert_eq!(names(&root, "unpushed:0"), ["empty"]);

    let list = gitter(&root, &["ls", "--json", "-f", "!name:empty", "-s", "unpushed"]);
    let list: Value = serde_json::from_slice(&list.stdout).unwrap();
    let details = |key: &str| {
        let list = list.as_array().unwrap().iter();
        list.map(|repo| (repo["name"].as_str().unwrap(), repo[key].clone()))
            .collect::<Vec<_>>()
    };
    let unpushed = [("up", Value::Null), ("plain", 1.into()), ("work", 2.into())];
    let shown: Vec<_> = details("unpushed")
        .into_iter()
        .map(|(n, v)| (n.trim_end_matches(".git"), v))
        .collect();
    assert_eq!(shown, unpushed);
    assert_eq!(details("upstream_gone")[1].1, "origin/local");
    let long = gitter(&root, &["ls", "--long", "-f", "name:plain"]);
    let long = String::from_utf8_lossy(&long.stdout).into_owned();
    assert!(long.contains("  upstream  origin/local  deleted\n"), "{long}");
    assert!(long.contains("  status    clean, 1 unpushed commit\n"), "{long}");
    assert!(!gitter(&root, &["-f", "unpushed:x", "ls"]).status.success());
    fs::remove_dir_all(root).unwrap();
}
