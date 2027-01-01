#[test]
fn list_displays_repository_details() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "path:.local+" }
        stdout: {
            r"^\./\.local/repo_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_02  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_03  feature/feature-3  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_04  feature/feature-4  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_05  feature/feature-5  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_06  detached  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_07  no commits  -  -  -$",
            r"^\./\.local/repo_bare_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_bare_06  detached  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/ign_10/repo_11  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
        }
        stderr: { }
    );
}
#[test]
fn list_aligns_repository_details() {
    gitter_test!(
        args: { "list", "-d", "3", "-f", "path:.local+" }
        stdout: {
            r"^\./\.local/repo_00         master             [0-9a-f]{8}  [ \d]\d h  indrajit$",
            r"^\./\.local/repo_02         master             [0-9a-f]{8}  [ \d]\d d  indrajit$",
            r"^\./\.local/repo_03         feature/feature-3  [0-9a-f]{8}  [ \d]\d d  indrajit$",
            r"^\./\.local/repo_04         feature/feature-4  [0-9a-f]{8}  [ \d]\d d  indrajit$",
            r"^\./\.local/repo_05         feature/feature-5  [0-9a-f]{8}  [ \d]\d d  indrajit$",
            r"^\./\.local/repo_06         detached           [0-9a-f]{8}  [ \d]\d d  indrajit$",
            r"^\./\.local/repo_07         no commits         -            -  -$",
            r"^\./\.local/repo_bare_00    master             [0-9a-f]{8}  [ \d]\d h  indrajit$",
            r"^\./\.local/repo_bare_06    detached           [0-9a-f]{8}  [ \d]\d d  indrajit$",
            r"^\./\.local/ign_10/repo_11  master             [0-9a-f]{8}  [ \d]\d d  indrajit$",
        }
        stderr: { }
    );
}

#[test]
fn list_filters_repositories_by_branch() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "branch:master && path:.local+" }
        stdout: {
            r"^\./\.local/repo_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_02  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_bare_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/ign_10/repo_11  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
        }
        stderr: { }
    );
}

#[test]
fn list_sorts_repositories_by_template() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-s", "{_branch:n_}{_name_}", "-f", "path:.local+" }
        stdout: {
            r"^\./\.local/repo_06  detached  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_07  no commits  -  -  -$",
            r"^\./\.local/repo_bare_06  detached  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_03  feature/feature-3  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_04  feature/feature-4  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_05  feature/feature-5  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_02  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/ign_10/repo_11  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_bare_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
        }
        stderr: { }
    );
}

mod sorting {
    use crate::support::{Outcome, git_command, gitter_command, init, outcome, stdout, temp_dir};
    use std::fs;
    use std::path::{Path, PathBuf};

    fn git(dir: &Path, date: i64, args: &[&str]) {
        let date = format!("{date} +0000");
        let dates = [("GIT_AUTHOR_DATE", &date), ("GIT_COMMITTER_DATE", &date)];
        stdout(git_command(dir).envs(dates).args(args));
    }

    /// Bytes that git cannot compress.
    fn noise(length: usize) -> Vec<u8> {
        let mut state = 1u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state as u8
        };
        (0..length).map(|_| next()).collect()
    }

    /// Repositories whose values are in another order as text: `(path, days since the latest
    /// commit, commits, bytes)`, and `none` without commits.
    fn workspace(name: &str) -> PathBuf {
        let root = temp_dir(&format!("sort-{name}"));
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();
        let days_ago = |days: i64| now.as_secs() as i64 - days * 24 * 60 * 60;
        for (path, days, commits, bytes) in [
            ("a", 9, 10, 2_500_000),
            ("b", 10, 9, 300_000),
            ("sub/c", 400, 2, 10),
            ("none", 0, 0, 0),
        ] {
            let dir = root.join(path);
            init(&dir);
            if commits == 0 {
                continue;
            }
            fs::write(dir.join("file"), noise(bytes)).unwrap();
            git(&dir, 0, &["add", "."]);
            for commit in (0..commits).rev() {
                let date = days_ago(days) - commit;
                git(&dir, date, &["commit", "-q", "--allow-empty", "-m", "x"]);
            }
        }
        root
    }

    fn gitter(root: &Path, args: &[&str]) -> Outcome {
        outcome(gitter_command(root).args(["ls", "-a", "never"]).args(args))
    }

    #[test]
    fn list_sorts_numbers_sizes_and_times_by_value() {
        let root = workspace("value");
        let names = |args: &[&str]| {
            let (status, out, err) = gitter(&root, &[&["-t", "{_name_}"], args].concat());
            assert_eq!((status, err.as_str()), (0, ""), "{args:?}");
            out.lines().collect::<Vec<_>>().join(" ")
        };
        for (sort, expected) in [
            // From the oldest to the latest, and from the smallest to the largest.
            ("time", "none c b a"),
            ("{_time:a_}", "none c b a"),
            ("size", "none c b a"),
            ("{_size_}", "none c b a"),
            ("commits", "none c b a"),
            ("{_commit:c_}", "none c b a"),
            // An age is the other way round, and a missing one still comes first.
            ("{_time:r_}", "none a b c"),
            ("{_time:rc_}", "none a b c"),
            // Text as text.
            ("name", "a b c none"),
            ("path", "a b none c"),
            // One value after the other.
            ("{_nesting_}{_commit:c_}", "none b a c"),
            ("{_branch:n_} {_time:r_}", "none a b c"),
            // The path decides between equal ones, and is the default.
            ("stash", "a b none c"),
            ("ahead", "a b none c"),
        ] {
            assert_eq!(names(&["-s", sort]), expected, "{sort:?}");
            let reversed: Vec<_> = expected.split(' ').rev().collect();
            assert_eq!(names(&["-r", "-s", sort]), reversed.join(" "), "{sort:?}");
        }
        assert_eq!(names(&[]), "a b none c");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn unknown_sort_orders_are_errors() {
        let root = temp_dir("sort-none");
        for (sort, problem) in [("tiem", "tiem"), ("", "it is empty")] {
            let (status, out, err) = gitter(&root, &["-s", sort]);
            assert_eq!((status, out.as_str()), (2, ""));
            let expected = format!("\
error: invalid sort order: {problem}
  tip: use a template such as `{{_name_}}`, or one of path, name, branch, author, language, remote, \
time, fetched, size, commits, changes, ahead, behind, unpushed, unreleased, stash
");
            assert_eq!(err, expected);
        }
        fs::remove_dir_all(root).unwrap();
    }
}

mod long {
    use crate::support::{
        Outcome, git_command, gitter_command, init, outcome, stdout, temp_dir, with_time_limit,
    };
    use std::fs;
    use std::path::{Path, PathBuf};

    fn git(dir: &Path, args: &[&str]) {
        let date = "2020-02-03T04:05:06 +0000";
        let author = ["-c", "user.name=Ada", "-c", "user.email=ada@example.com"];
        let dates = [("GIT_AUTHOR_DATE", date), ("GIT_COMMITTER_DATE", date)];
        stdout(git_command(dir).envs(dates).args(author).args(args));
    }

    fn workspace(name: &str) -> PathBuf {
        temp_dir(&format!("long-{name}")).canonicalize().unwrap()
    }

    /// A repository with a commit and its own user.
    fn repository(root: &Path, path: &str) -> PathBuf {
        let dir = root.join(path);
        init(&dir);
        git(&dir, &["config", "user.name", "Grace"]);
        git(&dir, &["config", "user.email", "grace@example.com"]);
        fs::write(dir.join("file"), "one\n").unwrap();
        git(&dir, &["add", "."]);
        git(&dir, &["commit", "-q", "-m", "first commit", "-m", "More about it."]);
        dir
    }

    fn gitter(root: &Path, args: &[&str]) -> Outcome {
        let mut command = gitter_command(root);
        // Not the git configuration of whoever runs the tests.
        command.env("TZ", "UTC").envs([("HOME", root), ("XDG_CONFIG_HOME", root)]);
        outcome(command.args(args))
    }

    /// The output, with fixed text for the hash, the age and the size, which vary.
    fn long(root: &Path, args: &[&str]) -> String {
        let (status, out, err) = gitter(root, args);
        assert_eq!((status, err.as_str()), (0, ""), "{args:?}");
        let replace = |text: &str, pattern: &str, with: &str| {
            regex::Regex::new(pattern).unwrap().replace_all(text, with).into_owned()
        };
        let out = replace(&out, r"(?m)^  commit    [0-9a-f]{8}  ", "  commit    HASH  ");
        let out = replace(&out, r"(?m)^(  date      .*)  \d+ y ago$", "$1  AGE ago");
        let out = replace(&out, r"(?m)^  fetched   \d+ s ago$", "  fetched   AGE ago");
        replace(&out, r"(?m)^  size      [\d.]+[BKM]$", "  size      SIZE")
    }

    #[test]
    fn list_long_prints_every_detail() {
        let root = workspace("full");
        let api = repository(&root, "libs/api");
        git(&root, &["clone", "-q", "--bare", "libs/api", "origin.git"]);
        git(&api, &["remote", "add", "origin", "../../origin.git"]);
        git(&api, &["remote", "add", "up", "https://example.com/up.git"]);
        git(&api, &["remote", "set-url", "--push", "up", "https://example.com/push.git"]);
        git(&api, &["fetch", "-q", "origin", "main"]);
        git(&api, &["update-ref", "refs/remotes/origin/main", "FETCH_HEAD"]);
        git(&api, &["branch", "-q", "-u", "origin/main"]);
        git(&api, &["symbolic-ref", "refs/remotes/origin/HEAD", "refs/remotes/origin/main"]);
        git(&api, &["commit", "-q", "--allow-empty", "-m", "second commit"]);
        git(&api, &["tag", "v1"]);
        git(&api, &["tag", "v2"]);
        fs::write(api.join("file"), "stash me\n").unwrap();
        git(&api, &["stash", "-q"]);
        fs::write(api.join("new"), "").unwrap();
        fs::write(root.join("not-a-repository"), "").unwrap();

        let expected = format!(
            "\
./libs/api
  path      {}
  branch    main
  default   main
  upstream  origin/main  1 ahead, 0 behind
  status    1 uncommitted change, 1 unpushed commit
  commit    HASH  second commit
  author    Ada <ada@example.com>
  date      2020-02-03 04:05:06  AGE ago
  release   v1  0 commits since
  remote    origin  ../../origin.git
            up      https://example.com/up.git  (push: https://example.com/push.git)
  fetched   AGE ago
  counts    2 commits, 1 contributor, 3 branches, 2 tags, 1 stash, 0 linked worktrees
  code      -
  size      SIZE
  user      Grace <grace@example.com>
",
            api.display()
        );
        for args in [&["ls", "--long"][..], &["list", "-l"], &["-r", "l", "-l"]] {
            let args = [args, &["-f", "name:api"]].concat();
            assert_eq!(long(&root, &args), expected, "{args:?}");
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn list_long_says_what_a_repository_lacks() {
        let root = workspace("less");
        let detached = repository(&root, "a-detached");
        git(&detached, &["checkout", "-q", "--detach"]);
        git(&root, &["clone", "-q", "--bare", "a-detached", "b-bare"]);
        git(&root.join("b-bare"), &["remote", "remove", "origin"]);
        fs::create_dir(root.join("c-empty")).unwrap();
        git(&root.join("c-empty"), &["init", "-q", "-b", "main"]);
        git(&root.join("c-empty"), &["config", "user.name", "Grace"]);

        let out = long(&root, &["ls", "-l"]);
        let blocks: Vec<_> = out.split("\n\n").collect();
        assert_eq!(blocks.len(), 3, "{out}");
        let has = |block: &str, lines: &[&str]| {
            for line in lines {
                assert!(block.lines().any(|l| l == *line), "{line:?} in {block}");
            }
        };
        assert!(blocks[0].starts_with("./a-detached\n"), "{out}");
        has(blocks[0], &["  branch    detached", "  upstream  -"]);
        has(blocks[0], &["  status    clean, 1 unpushed commit"]);
        assert!(blocks[1].starts_with("./b-bare\n"), "{out}");
        has(blocks[1], &["  status    bare", "  remote    -", "  commit    HASH  first commit"]);
        let expected = format!(
            "\
./c-empty
  path      {}
  branch    no commits
  default   -
  upstream  -
  status    clean
  commit    -
  author    -
  date      -
  release   -
  remote    -
  fetched   -
  counts    0 commits, 0 contributors, 0 branches, 0 tags, 0 stashes, 0 linked worktrees
  code      -
  size      SIZE
  user      Grace
",
            root.join("c-empty").display()
        );
        assert_eq!(blocks[2], expected);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn list_long_shows_operations_in_progress() {
        let root = workspace("state");
        let repo = repository(&root, "repo");
        git(&repo, &["checkout", "-q", "-b", "other"]);
        git(&repo, &["commit", "-q", "--allow-empty", "-m", "other"]);
        git(&repo, &["checkout", "-q", "main"]);
        git(&repo, &["commit", "-q", "--allow-empty", "-m", "main"]);
        git(&repo, &["merge", "-q", "--no-commit", "--no-ff", "other"]);
        git(
            &root,
            &["clone", "-q", "--depth", "1", &format!("file://{}", repo.display()), "shallow"],
        );
        let out = long(&root, &["ls", "-l"]);
        let statuses: Vec<_> = out.lines().filter(|l| l.starts_with("  status")).collect();
        assert_eq!(
            statuses,
            [
                "  status    clean, 3 unpushed commits, merge in progress",
                "  status    clean, shallow"
            ]
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn list_long_with_other_options() {
        let root = workspace("options");
        repository(&root, "one");
        repository(&root, "two");
        // Sorted and filtered as the short list is.
        let names = |args: &[&str]| {
            let out = long(&root, args);
            out.lines()
                .filter(|l| !l.is_empty() && !l.starts_with(' '))
                .collect::<Vec<_>>()
                .join(" ")
        };
        assert_eq!(names(&["ls", "-l"]), "./one ./two");
        assert_eq!(names(&["ls", "-l", "-r"]), "./two ./one");
        assert_eq!(names(&["ls", "-l", "-f", "name:two"]), "./two");

        let (status, out, err) = gitter(&root, &["ls", "-l", "-f", "name:none"]);
        assert_eq!((status, out.as_str()), (0, ""));
        assert_eq!(err.lines().count(), 1, "{err}");

        let (_, out, _) = gitter(&root, &["ls", "-l", "--color", "always"]);
        assert!(out.starts_with("\u{1b}["), "{out:?}");

        let (status, out, err) = gitter(&root, &["ls", "--long", "--json"]);
        assert_eq!((status, out.as_str()), (2, ""));
        assert!(
            err.starts_with("error: the argument '--long' cannot be used with '--json'"),
            "{err}"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn lines_of_code_and_contributors() {
        let root = workspace("code");
        let repo = repository(&root, "repo");
        fs::write(repo.join("main.rs"), "// comment\n\nfn main() {\n    run();\n}\n").unwrap();
        fs::write(repo.join("lib.rs"), "fn run() {}\n").unwrap();
        fs::write(repo.join("a.toml"), "[a]\nb = 1\n").unwrap();
        fs::write(repo.join(".gitignore"), "ignored.rs\n").unwrap();
        fs::write(repo.join("ignored.rs"), "fn ignored() {}\n").unwrap();
        git(&repo, &["add", "."]);
        for author in [
            "Ada <ada@example.com>",
            "Ada L. <ADA@example.com>",
            "Grace <grace@example.com>",
            "Grace <grace@old.example.com>",
            // Without an email, by name.
            "Alan <>",
            "Edsger <>",
        ] {
            git(&repo, &["commit", "-q", "--allow-empty", "-m", "x", "--author", author]);
        }
        // Only the current branch counts.
        git(&repo, &["checkout", "-q", "-b", "other"]);
        git(&repo, &["commit", "-q", "--allow-empty", "-m", "x", "--author", "Bob <bob@x>"]);
        git(&repo, &["checkout", "-q", "main"]);
        // Its neighbour has code, but a bare repository has no files.
        git(&root, &["init", "-q", "--bare", "bare.git"]);

        let details = |name: &str| {
            let out = long(&root, &["ls", "-l", "-f", &format!("name:{name}")]);
            let line = |label: &str| {
                let line = out.lines().find_map(|l| l.strip_prefix(&format!("  {label:<8}  ")));
                line.unwrap_or_else(|| panic!("no {label} in {out}")).to_string()
            };
            (line("code"), line("counts"))
        };
        let (code, counts) = details("repo");
        assert_eq!(code, "6 lines  Rust 4, TOML 2");
        assert!(counts.starts_with("7 commits, 5 contributors, 2 branches,"), "{counts}");
        assert_eq!(details("bare.git").0, "-");

        // The addresses of one person can be joined.
        let mailmap = "Grace <grace@example.com> <grace@old.example.com>\n";
        fs::write(repo.join(".mailmap"), mailmap).unwrap();
        assert!(details("repo").1.starts_with("7 commits, 4 contributors,"));

        let (_, out, _) = gitter(&root, &["ls", "--json", "-s", "name"]);
        let list: serde_json::Value = serde_json::from_str(&out).unwrap();
        let (bare, repo) = (&list[0], &list[1]);
        assert_eq!(repo["contributor_count"], 4);
        assert_eq!(repo["lines_of_code"], 6);
        assert_eq!(repo["language"], "Rust");
        let languages = serde_json::json!([
            {"name": "Rust", "lines_of_code": 4},
            {"name": "TOML", "lines_of_code": 2},
        ]);
        assert_eq!(repo["languages"], languages);
        assert_eq!(bare["language"], serde_json::Value::Null);
        assert_eq!(bare["languages"], serde_json::json!([]));
        assert_eq!((&bare["lines_of_code"], &bare["contributor_count"]), (&0.into(), &0.into()));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_single_line_of_code() {
        let root = workspace("one-line");
        let repo = repository(&root, "repo");
        fs::write(repo.join("main.rs"), "fn main() {}\n").unwrap();
        let out = long(&root, &["ls", "-l"]);
        assert!(out.contains("\n  code      1 line  Rust 1\n"), "{out}");
        fs::remove_dir_all(root).unwrap();
    }

    /// `work` and `other` are clones of `remote.git`, which has a commit more than `work` knows of.
    fn behind(name: &str) -> PathBuf {
        let root = workspace(name);
        repository(&root, "first");
        git(&root.join("first"), &["commit", "-q", "--allow-empty", "-m", "one"]);
        git(&root, &["clone", "-q", "--bare", "first", "remote.git"]);
        for clone in ["work", "other"] {
            git(&root, &["clone", "-q", "remote.git", clone]);
        }
        git(&root.join("other"), &["commit", "-q", "--allow-empty", "-m", "two"]);
        git(&root.join("other"), &["push", "-q", "origin", "HEAD"]);
        root
    }

    #[test]
    fn list_fetches_only_if_asked_to() {
        let root = behind("fetch");
        let list = ["ls", "-f", "behind:", "-t", "{_repo_} {_behind_}"];
        let (_, out, _) = gitter(&root, &list);
        assert_eq!(out, "");
        // Fetched before the filter looks.
        let (status, out, err) = gitter(&root, &[&list[..], &["--fetch"]].concat());
        assert_eq!(
            (status, out.trim(), err.as_str()),
            (0, "./work 1", "Fetching in 3 repositories ...\n")
        );

        let (status, _, err) = gitter(&root, &["-j2", "--timeout", "1mi", "ls", "--fetch"]);
        assert_eq!((status, err.as_str()), (0, "Fetching in 3 repositories ...\n"));
        let one = ["ls", "--fetch", "-f", "name:work"];
        assert_eq!(gitter(&root, &one).2, "Fetching in 1 repository ...\n");
        // It has no remote.
        assert_eq!(gitter(&root, &["ls", "--fetch", "-f", "name:first"]).2, "");
        let (status, _, err) = gitter(&root, &["-j2", "ls"]);
        assert!(status == 2 && err.contains("meta sync and --fetch"), "{err}");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_failed_fetch_is_a_warning() {
        let root = behind("fetch-fails");
        git(&root.join("other"), &["remote", "set-url", "origin", "../gone.git"]);
        let warning =
            "warning: ./other not fetched: '../gone.git' does not appear to be a git repository\n";
        let (status, out, err) = gitter(&root, &["ls", "--fetch", "--json"]);
        let list: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!((status, list.as_array().unwrap().len(), err.as_str()), (0, 4, warning));
        assert_eq!(gitter(&root, &["meta", "dump"]).0, 0);
        assert_eq!(gitter(&root, &["meta", "--fetch", "--json"]).2, warning);
        let note = "Fetching in 3 repositories ...\n";
        assert!(gitter(&root, &["tidy", "--fetch"]).2.starts_with(note));
        assert!(gitter(&root, &["meta", "--fetch"]).2.starts_with(note));

        // With a remote that does not answer, it takes no longer than the limit.
        git(&root.join("other"), &["config", "remote.origin.uploadpack", "sleep 60;"]);
        git(&root.join("other"), &["remote", "set-url", "origin", "../remote.git"]);
        with_time_limit(|limit| {
            let (status, _, err) = gitter(&root, &["--timeout", limit, "ls", "--fetch"]);
            let warning = format!("warning: ./other not fetched: stopped after {limit}\n");
            ((status, err), (0, format!("{note}{warning}")))
        });

        // An invalid filter stops before anything is fetched.
        let (status, _, err) = gitter(&root, &["ls", "--fetch", "-f", "nothing:x"]);
        assert!(status == 2 && !err.contains("fetched"), "{err}");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn only_what_failed_is_fetched_with_failed() {
        let root = behind("fetch-failed");
        git(&root.join("other"), &["remote", "set-url", "origin", "../gone.git"]);
        let failing = ["exec", "-q", "sh", "-c", "test {_name_} != work"];
        assert_eq!(gitter(&root, &failing).0, 1);

        for command in [&["ls", "-t", "{_repo_} {_behind_}"][..], &["tidy"]] {
            let (status, _, err) = gitter(&root, &[&["--failed"], command, &["--fetch"]].concat());
            assert!(status == 0 && err.contains("Only where a command failed"), "{err}");
            assert!(!err.contains("not fetched"), "{command:?}: {err}");
        }
        let (_, out, _) = gitter(&root, &["--failed", "ls", "-t", "{_repo_} {_behind_}"]);
        assert_eq!(out, "./work 1\n");
        // Without it, there would be a warning.
        assert!(gitter(&root, &["ls", "--fetch"]).2.contains("./other not fetched"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_filter_chooses_where_to_fetch() {
        let root = workspace("fetch-filter");
        for name in ["one", "two", "a/b/deep"] {
            let repo = repository(&root, name);
            git(&repo, &["commit", "-q", "--allow-empty", "-m", "one"]);
            git(&repo, &["remote", "add", "origin", &format!("/nothing/{name}.git")]);
        }
        fs::write(root.join("one/new"), "").unwrap();
        git(&root.join("one"), &["checkout", "-q", "-b", "topic"]);
        assert_eq!(gitter(&root, &["-d4", "meta", "dump"]).0, 0);
        assert_eq!(gitter(&root, &["meta", "label", "team", "one"]).0, 0);

        // The deep one is recorded, but the search does not find it.
        for command in [&["ls"][..], &["tidy"], &["meta", "status"]] {
            let fetched = |filter: &str| {
                let args = [&["-d1", "-f", filter], command, &["--fetch"]].concat();
                let err = gitter(&root, &args).2;
                ["./one", "./two", "./a/b/deep"]
                    .map(|repo| err.contains(&format!("{repo} not fetched")))
            };
            let meta = command[0] == "meta";
            for filter in ["name:one", "dirty:", "branch:topic", "label:team", "remote:+one.git"] {
                assert_eq!(fetched(filter), [true, false, false], "{command:?} {filter}");
            }
            assert_eq!(fetched("name:deep"), [false, false, meta], "{command:?}");
            // Known only after fetching.
            for filter in ["behind:", "!ahead:", "name:one && behind:", "active:<1d"] {
                assert_eq!(fetched(filter), [true, true, meta], "{command:?} {filter}");
            }
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn nothing_is_fetched_if_the_command_cannot_go_on() {
        let root = behind("fetch-stops");
        git(&root.join("other"), &["remote", "set-url", "origin", "../gone.git"]);
        fs::write(root.join(".gitter.meta.toml"), "not a metafile").unwrap();
        for (args, code) in [
            (&["ls", "--sort", "nothing"][..], 2),
            (&["ls", "-f", "label:x"], 1), // which needs the metafile
            (&["ls", "--failed"], 1),      // no command has failed yet
            (&["meta"], 1),
        ] {
            let (status, out, err) = gitter(&root, &[args, &["--fetch"]].concat());
            assert_eq!((status, out.as_str()), (code, ""), "{args:?}: {err}");
            assert!(err.starts_with("error: "), "{args:?}: {err}");
            let fetched = err.contains("Fetching") || err.contains("not fetched");
            assert!(!fetched, "{args:?}: {err}");
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn meta_status_also_fetches_what_the_search_does_not_find() {
        let root = behind("fetch-deep");
        fs::create_dir_all(root.join("a/b/c")).unwrap();
        fs::rename(root.join("work"), root.join("a/b/c/work")).unwrap();
        let url = root.join("remote.git");
        git(&root.join("a/b/c/work"), &["remote", "set-url", "origin", url.to_str().unwrap()]);
        assert_eq!(gitter(&root, &["-d4", "meta", "dump"]).0, 0);
        let (_, out, err) = gitter(&root, &["meta", "--fetch", "-f", "behind:"]);
        assert!(out.contains("./a/b/c/work") && !err.contains("warning"), "{out}{err}");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn meta_status_can_fetch_first() {
        for args in [
            &["meta", "--fetch"][..],
            &["meta", "status", "--fetch"],
            &["meta", "--fetch", "status"],
        ] {
            let root = behind("fetch-meta");
            assert_eq!(gitter(&root, &["meta", "dump"]).0, 0);
            let filter = ["-f", "behind:"];
            assert!(!gitter(&root, &[&filter[..], &["meta"]].concat()).1.contains("./work"));
            let (_, out, err) = gitter(&root, &[&filter[..], args].concat());
            assert!(out.contains("./work") && !err.contains("warning"), "{args:?} {out} {err}");
            // It has nothing to compare with a remote.
            let (status, _, err) = gitter(&root, &["meta", "--fetch", "list"]);
            assert!(status == 2 && err.contains("does not use --fetch"), "{err}");
            fs::remove_dir_all(root).unwrap();
        }
    }
}
