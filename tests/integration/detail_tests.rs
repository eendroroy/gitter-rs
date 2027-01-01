//! Filters, placeholders and orders for branches, tags and other details.
#![cfg(unix)]

use crate::support::{Outcome, git, git_command, gitter_command, init, outcome, temp_dir};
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

#[test]
fn release_is_the_latest_tag_in_the_history() {
    let root = workspace("release", &["api", "cli", "never", "odd", "web"]);
    init(&root.join("empty"));
    let tag = |repo: &str, tag: &str| git(&root.join(repo), &["tag", tag]);
    let commits = |repo: &str, count: usize| {
        (0..count).for_each(|_| commit(&root.join(repo), "more"));
    };
    tag("api", "v1.3.0");
    commits("api", 1);
    // One with a message comes before others on the same commit, as in Git.
    git(&root.join("api"), &["tag", "-a", "-m", "x", "v1.4.0-rc-1"]);
    tag("api", "v1.4.0");
    commits("api", 11);
    tag("cli", "v0.9");
    commits("cli", 2);
    // Moved on to version 2, but with the old tags.
    tag("web", "v1.0.0");
    commits("web", 1);
    tag("web", "v2.0.0");
    // On another branch, so not in the history.
    git(&root.join("never"), &["switch", "-q", "-c", "release"]);
    commits("never", 1);
    tag("never", "v3");
    git(&root.join("never"), &["switch", "-q", "main"]);
    // The name of a tag, and not the lack of one.
    tag("odd", "untagged");

    let line = "{_name_} {_release_} {_unreleased_}";
    let expected = "api v1.4.0-rc-1 11\ncli v0.9 2\nempty - -\nnever untagged -\nodd untagged 0\n\
        web v2.0.0 0\n";
    assert_eq!(list(&root, line), expected);
    let in_command =
        |repo| (value(&root, repo, "{_release_}"), value(&root, repo, "{_unreleased_}"));
    assert_eq!(in_command("never"), ("untagged".to_string(), String::new()));
    assert_eq!(in_command("cli"), ("v0.9".to_string(), "2".to_string()));

    for (filter, expected) in [
        ("release:", "api cli odd web"),
        ("!release:", "empty never"),
        ("release:untagged", "empty never odd"),
        ("release:v1.+", "api"),
        ("release:v2.0.0", "web"),
        ("unreleased:", "api cli"),
        ("unreleased:>9", "api"),
        ("unreleased:<3", "cli odd web"),
        ("unreleased:0", "odd web"),
        // Those without any tag too, as nobody knows.
        ("!unreleased:", "empty never odd web"),
    ] {
        assert_eq!(names(&root, filter), expected, "{filter}");
    }
    refuses(&root, "unreleased:many");

    // By number: 2 before 11.
    let (_, out, _) =
        gitter(&root, &["ls", "-f", "unreleased:", "-s", "unreleased", "-t", "{_name_}"]);
    assert_eq!(out, "cli\napi\n");
    let (api, never) = (json(&root, "api"), json(&root, "never"));
    assert_eq!((api["release"].as_str(), api["unreleased"].as_u64()), {
        (Some("v1.4.0-rc-1"), Some(11))
    });
    assert!(never["release"].is_null() && never["unreleased"].is_null());
    let (_, out, _) = gitter(&root, &["ls", "-l", "-f", "name:cli || name:never || name:empty"]);
    let lines: Vec<_> = out.lines().filter(|line| line.starts_with("  release")).collect();
    let expected = ["  release   v0.9  2 commits since", "  release   -", "  release   untagged"];
    assert_eq!(lines, expected);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn release_only_knows_the_history_that_is_there() {
    let root = workspace("release-shallow", &["a"]);
    git(&root.join("a"), &["tag", "v1"]);
    commit(&root.join("a"), "two");
    commit(&root.join("a"), "three");
    let url = format!("file://{}", root.join("a").display());
    git(&root, &["clone", "-q", "--depth", "2", &url, "b"]);
    assert_eq!(list(&root, "{_name_} {_release_}"), "a v1\nb untagged\n");

    assert_eq!((names(&root, "shallow:"), names(&root, "!shallow:")), ("b".into(), "a".into()));
    refuses(&root, "shallow:yes");
    assert_eq!(gitter(&root, &["-f", "shallow:", "fetch", "-q", "--unshallow"]).0, 0);
    assert_eq!((names(&root, "shallow:"), names(&root, "release:v1")), ("".into(), "a b".into()));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn branches_are_all_local_ones() {
    let root = workspace("branches", &["a", "b", "c"]);
    git(&root.join("a"), &["branch", "feature/login"]);
    git(&root.join("b"), &["switch", "-q", "-c", "c++"]);
    // One that is only on the remote does not count.
    git(&root.join("c"), &["update-ref", "refs/remotes/origin/feature/login", "HEAD"]);
    git(&root.join("c"), &["checkout", "-q", "--detach"]);
    init(&root.join("empty"));
    for (filter, expected) in [
        ("branches:feature/login", "a"),
        ("branches:feature+", "a"),
        ("branches:+login", "a"),
        ("branches:\"c++\"", "b"),
        ("branches:main", "a b c"),
        ("branch:main", "a"),
        ("branches:", "a b c"),
        ("!branches:", "empty"),
        ("!branches:main || branches:feature/login", "a empty"),
    ] {
        assert_eq!(names(&root, filter), expected, "{filter}");
    }
    // A linked worktree has the same ones.
    git(&root.join("a"), &["worktree", "add", "-q", "../a2", "-b", "linked"]);
    let args = ["--worktrees", "ls", "-f", "branches:feature/login", "-t", "{_name_}"];
    assert_eq!(gitter(&root, &args).1, "a\na2\n");
    let args = ["-f", "branches:feature/login", "switch", "-q", "feature/login"];
    assert_eq!((gitter(&root, &args).0, names(&root, "branch:feature/login")), (0, "a".into()));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn tag_is_on_the_current_commit_and_tags_are_all() {
    let root = workspace("tags", &["exact", "moved", "never", "several"]);
    init(&root.join("empty"));
    let tag = |repo: &str, args: &[&str]| git(&root.join(repo), &[&["tag"], args].concat());
    tag("exact", &["v1.2.0"]);
    // The example in the documentation.
    tag("moved", &["v1.0.0"]);
    commit(&root.join("moved"), "two");
    tag("moved", &["-a", "-m", "x", "v2.0.0"]);
    ["a", "b", "c"].iter().for_each(|message| commit(&root.join("moved"), message));
    // Git chooses the one with a message.
    tag("several", &["a/plain"]);
    tag("several", &["-a", "-m", "x", "v1.2.0"]);

    let expected = "empty -\nexact v1.2.0\nmoved untagged\nnever untagged\nseveral v1.2.0\n";
    assert_eq!(list(&root, "{_name_} {_tag:n_}"), expected);
    assert_eq!(value(&root, "never", "{_tag:n_}"), "untagged");
    assert_eq!(value(&root, "several", "{_tag:n_}"), "v1.2.0");
    for (filter, expected) in [
        ("tag:", "exact several"),
        ("tag:untagged", "empty moved never"),
        ("tag:v1.2.0", "exact several"),
        // Any of them, also one that is not shown.
        ("tag:a/plain", "several"),
        ("tag:v1.+", "exact several"),
        ("tags:v1.+", "exact moved several"),
        ("tags:v2.0.0", "moved"),
        ("release:v1.+", "exact several"),
        ("!tags:v1.2.0", "empty moved never"),
        ("tags:v1.+ && !tags:v2.+", "exact several"),
        ("tags:", "exact moved several"),
        ("tags:untagged", ""),
        ("unreleased:3", "moved"),
    ] {
        assert_eq!(names(&root, filter), expected, "{filter}");
    }
    assert_eq!(json(&root, "exact")["tag"], "v1.2.0");
    assert!(json(&root, "moved")["tag"].is_null());

    // Each linked worktree has a commit of its own.
    git(&root.join("moved"), &["worktree", "add", "-q", "--detach", "../old", "v1.0.0"]);
    let args = ["--worktrees", "ls", "-f", "tag:v1.0.0", "-t", "{_name_} {_tag:n_}"];
    assert_eq!(gitter(&root, &args).1, "old v1.0.0\n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn details_of_what_is_not_cloned_are_not_known() {
    let root = temp_dir("detail-missing");
    let meta =
        "version = 1\n\n[[repos]]\npath = \"gone\"\nurl = \"https://example.com/gone.git\"\n";
    fs::write(root.join(".gitter.meta.toml"), meta).unwrap();
    let list = |filter: &str| outcome(gitter_command(&root).args(["meta", "list", "-f", filter])).1;
    for filter in [
        "default:",
        "branches:",
        "tag:",
        "tag:untagged",
        "tags:",
        "release:",
        "release:untagged",
        "unreleased:0",
        "user:",
        "shallow:",
        "changes:0",
        "fetched:<1y",
    ] {
        assert_eq!(list(filter), "", "{filter}");
        assert!(list(&format!("!{filter}")).starts_with("./gone"), "{filter}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn user_is_who_would_commit() {
    let root = workspace("user", &["global", "work"]);
    git(&root.join("work"), &["config", "user.name", "Ada Lovelace"]);
    git(&root.join("work"), &["config", "user.email", "ada@work.example"]);
    fs::write(root.join(".gitconfig"), "[user]\nemail = me@home.example\n").unwrap();
    let names = |filter: &str| {
        let mut command = gitter_command(&root);
        command.args(["ls", "-f", filter, "-t", "{_name_}"]);
        // The user of the tests would hide those in the files.
        command.env("HOME", &root).env("XDG_CONFIG_HOME", &root);
        command.env("GIT_CONFIG_COUNT", "0").env("GIT_CONFIG_NOSYSTEM", "1");
        outcome(&mut command).1
    };
    for (filter, expected) in [
        ("user:ada@work.example", "work\n"),
        ("user:\"Ada Lovelace\"", "work\n"),
        ("user:+@home.example", "global\n"),
        ("!user:ada@work.example", "global\n"),
        ("user:", "global\nwork\n"),
        ("user:nobody", ""),
    ] {
        assert_eq!(names(filter), expected, "{filter}");
    }
    // Unlike the author, it does not depend on the commits.
    assert_eq!(names("author:ada@work.example"), "");
    fs::write(root.join(".gitconfig"), "").unwrap();
    assert_eq!(names("!user:"), "global\n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn changes_are_counted_by_file() {
    let root = workspace("changes", &["clean", "few", "many", "moved"]);
    let write = |repo: &str, file: &str| {
        let path = root.join(repo).join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, format!("{file}\n").repeat(20)).unwrap();
    };
    // Ignored files do not count.
    write("clean", "target/x");
    fs::write(root.join("clean/.git/info/exclude"), "target\n").unwrap();
    // One is changed both in the index and on disk, and one is new.
    write("few", "a");
    git(&root.join("few"), &["add", "a"]);
    fs::write(root.join("few/a"), "again").unwrap();
    write("few", "b");
    // Each file in a new directory.
    (0..12).for_each(|number| write("many", &format!("new/{number}")));
    write("moved", "before");
    git(&root.join("moved"), &["add", "before"]);
    commit(&root.join("moved"), "file");
    git(&root.join("moved"), &["mv", "before", "after"]);
    git(&root, &["clone", "-q", "--bare", "clean", "bare"]);

    let expected = "bare -\nclean 0\nfew 2\nmany 12\nmoved 1\n";
    assert_eq!(list(&root, "{_name_} {_changes_}"), expected);
    assert_eq!((value(&root, "bare", "{_changes_}"), value(&root, "clean", "{_changes_}")), {
        (String::new(), "0".to_string())
    });
    for (filter, expected) in [
        ("changes:", "few many moved"),
        ("dirty:", "few many moved"),
        ("changes:>2", "many"),
        ("changes:<2", "clean moved"),
        ("changes:0", "clean"),
        ("!changes:", "bare clean"),
    ] {
        assert_eq!(names(&root, filter), expected, "{filter}");
    }
    let args = ["ls", "-s", "changes", "-r", "-t", "{_name_}"];
    assert_eq!(gitter(&root, &args).1, "many\nfew\nmoved\nclean\nbare\n");
    let (many, bare) = (json(&root, "many"), json(&root, "bare"));
    assert_eq!((many["changes"].as_u64(), many["dirty"].as_bool()), (Some(12), Some(true)));
    assert!(bare["changes"].is_null() && bare["dirty"] == false);
    let (_, out, _) = gitter(&root, &["ls", "-l", "-f", "name:many"]);
    assert!(out.contains("\n  status    12 uncommitted changes, 1 unpushed commit\n"), "{out}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn web_page_comes_from_the_address_without_its_password() {
    let root = workspace("web", &["https", "local", "none", "ssh"]);
    for (repo, url) in [
        ("https", "https://ada:secret@example.com:8443/team/api.git"),
        ("local", "../none"),
        ("ssh", "git@example.com:team/api.git"),
    ] {
        git(&root.join(repo), &["remote", "add", "origin", url]);
    }
    let expected = "https https://example.com:8443/team/api\nlocal -\nnone -\n\
        ssh https://example.com/team/api\n";
    assert_eq!(list(&root, "{_name_} {_remote:w_}"), expected);
    // Commands get the password in the address, but not here.
    assert!(value(&root, "https", "{_remote:f_}").contains("secret"));
    assert_eq!(value(&root, "https", "{_remote:w_}"), "https://example.com:8443/team/api");
    assert_eq!(value(&root, "local", "{_remote:w_}"), "");
    assert_eq!(json(&root, "ssh")["remote"]["web_url"], "https://example.com/team/api");
    assert!(json(&root, "local")["remote"]["web_url"].is_null());
    let (_, out, _) = gitter(&root, &["ls", "-l"]);
    let pages: Vec<_> = out.lines().filter(|line| line.starts_with("  web ")).collect();
    let expected = [
        "  web       https://example.com:8443/team/api",
        "  web       https://example.com/team/api",
    ];
    assert_eq!(pages, expected);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn fetched_is_the_time_of_the_last_successful_fetch() {
    let root = workspace("fetched", &["remote"]);
    for repo in ["fresh", "new", "old"] {
        git(&root, &["clone", "-q", "remote", repo]);
    }
    let fetch_head = |repo: &str| root.join(repo).join(".git/FETCH_HEAD");
    let made = |path: &Path, days: u64| {
        let time = std::time::SystemTime::now() - std::time::Duration::from_secs(days * 86400);
        fs::File::options().append(true).open(path).unwrap().set_modified(time).unwrap();
    };
    for repo in ["new", "old"] {
        git(&root.join(repo), &["fetch", "-q"]);
    }
    made(&fetch_head("new"), 1);
    made(&fetch_head("old"), 20);

    let expected = "fresh -\nnew 24 h\nold 20 d\nremote -\n";
    assert_eq!(list(&root, "{_name_} {_fetched:r_}"), expected);
    assert_eq!(value(&root, "fresh", "{_fetched:r_}"), "");
    for (filter, expected) in [
        ("fetched:<7d", "new"),
        ("fetched:>7d", "old"),
        ("fetched:20d", "old"),
        ("!fetched:<7d", "fresh old remote"),
    ] {
        assert_eq!(names(&root, filter), expected, "{filter}");
    }
    refuses(&root, "fetched:");
    refuses(&root, "fetched:soon");
    // What is not known, and then the latest.
    let (_, out, _) = gitter(&root, &["ls", "-s", "fetched", "-t", "{_name_}"]);
    assert_eq!(out, "fresh\nremote\nnew\nold\n");
    let day = json(&root, "new")["fetched_at"].as_i64().unwrap()
        - json(&root, "old")["fetched_at"].as_i64().unwrap();
    assert!((day - 19 * 86400).abs() < 60, "{day}");
    assert!(json(&root, "fresh")["fetched_at"].is_null());

    // A linked worktree has a file of its own, but what it fetches is for all of them.
    git(&root.join("old"), &["worktree", "add", "-q", "--detach", "../linked"]);
    assert_eq!(names(&root, "fetched:<7d"), "new");
    git(&root.join("linked"), &["fetch", "-q"]);
    let args = ["--worktrees", "ls", "-f", "fetched:<1h", "-t", "{_name_}"];
    assert_eq!(gitter(&root, &args).1, "linked\nold\n");

    // A fetch that fails removes the time.
    git(&root.join("new"), &["remote", "set-url", "origin", "../nowhere"]);
    assert_eq!(gitter(&root, &["-f", "name:new", "fetch", "-q"]).0, 1);
    assert_eq!(names(&root, "!fetched:<7d"), "fresh new remote");
    // One of gitter counts too.
    assert_eq!(gitter(&root, &["ls", "--fetch", "-f", "name:fresh"]).0, 0);
    assert_eq!(names(&root, "fetched:<1h"), "fresh old");
    fs::remove_dir_all(root).unwrap();
}

/// Each commit is half an hour older or younger than a number of days. In some of these, the clocks
/// were changed since then, whenever this test runs.
#[test]
fn active_is_right_after_the_clocks_have_changed() {
    let root = temp_dir("detail-clocks");
    let now = chrono::Utc::now().timestamp();
    for days in [60, 120, 180, 240, 300] {
        for (name, seconds) in [("older", 1800), ("younger", -1800)] {
            let repo = root.join(format!("{name}-{days}"));
            init(&repo);
            let date = format!("{} +0000", now - days * 86400 - seconds);
            let mut command = git_command(&repo);
            command.args(["commit", "-q", "--allow-empty", "-m", "x"]);
            command.env("GIT_AUTHOR_DATE", &date).env("GIT_COMMITTER_DATE", &date);
            assert!(command.status().unwrap().success());
        }
        for (sign, expected) in [("<", "younger"), (">", "older")] {
            let filter = format!("name:+-{days} && active:{sign}{days}d");
            let mut command = gitter_command(&root);
            command.env("TZ", "EST5EDT,M3.2.0,M11.1.0");
            let (_, out, err) = outcome(command.args(["ls", "-f", &filter, "-t", "{_name_}"]));
            assert_eq!(out, format!("{expected}-{days}\n"), "{filter}: {err}");
        }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn an_unknown_age_is_one_warning_for_each_repository() {
    let root = workspace("no-age", &["full"]);
    for repo in ["new-b", "new-a"] {
        init(&root.join(repo));
    }
    let warning = "warning: new-a has no commits, so its age is unknown\n\
        warning: new-b has no commits, so its age is unknown\n";
    for (filter, expected, warnings) in [
        ("active:<1d || active:>2d", "full\n", warning),
        ("!active:<1d && !active:>2d", "new-a\nnew-b\n", warning),
        ("name:full && active:<1d", "full\n", ""), // it does not matter for the others
    ] {
        let (status, out, err) = gitter(&root, &["ls", "-f", filter, "-t", "{_name_}"]);
        assert_eq!((status, out.as_str(), err.as_str()), (0, expected, warnings), "{filter}");
    }
    // The same for a command that gets them from the metafile.
    let metafile =
        "version = 1\n\n[[repos]]\npath = \"gone\"\nurl = \"https://example.com/gone.git\"\n";
    fs::write(root.join(".gitter.meta.toml"), metafile).unwrap();
    let (_, out, err) = gitter(&root, &["meta", "list", "-f", "active:<1d || active:>2d"]);
    assert_eq!(out, "");
    assert_eq!(err.matches("warning: gone is not cloned yet, so its age is unknown\n").count(), 1);
    fs::remove_dir_all(root).unwrap();
}
