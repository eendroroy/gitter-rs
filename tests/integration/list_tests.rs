#[test]
fn list_displays_repository_details() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "path:.local+" }
        stdout: {
            r"^\.local/repo_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_02  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_03  feature/feature-3  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_04  feature/feature-4  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_05  feature/feature-5  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_06  detached  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_07  no commits  -  -  -$",
            r"^\.local/repo_bare_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit  bare$",
            r"^\.local/repo_bare_06  detached  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit  bare$",
            r"^\.local/ign_10/repo_11  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
        }
        stderr: { }
    );
}
#[test]
fn list_aligns_repository_details() {
    gitter_test!(
        args: { "list", "-d", "3", "-f", "path:.local+" }
        stdout: {
            r"^\.local/repo_00         master             [0-9a-f]{8}  [ \d]\d h  indrajit$",
            r"^\.local/repo_02         master             [0-9a-f]{8}  [ \d]\d d  indrajit$",
            r"^\.local/repo_03         feature/feature-3  [0-9a-f]{8}  [ \d]\d d  indrajit$",
            r"^\.local/repo_04         feature/feature-4  [0-9a-f]{8}  [ \d]\d d  indrajit$",
            r"^\.local/repo_05         feature/feature-5  [0-9a-f]{8}  [ \d]\d d  indrajit$",
            r"^\.local/repo_06         detached           [0-9a-f]{8}  [ \d]\d d  indrajit$",
            r"^\.local/repo_07         no commits         -            -  -$",
            r"^\.local/repo_bare_00    master             [0-9a-f]{8}  [ \d]\d h  indrajit  bare$",
            r"^\.local/repo_bare_06    detached           [0-9a-f]{8}  [ \d]\d d  indrajit  bare$",
            r"^\.local/ign_10/repo_11  master             [0-9a-f]{8}  [ \d]\d d  indrajit$",
        }
        stderr: { }
    );
}

#[test]
fn list_filters_repositories_by_branch() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "branch:master && path:.local+" }
        stdout: {
            r"^\.local/repo_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_02  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_bare_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit  bare$",
            r"^\.local/ign_10/repo_11  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
        }
        stderr: { }
    );
}

#[test]
fn list_sorts_repositories_by_template() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-s", "{_branch:n_}{_name_}", "-f", "path:.local+" }
        stdout: {
            r"^\.local/repo_06  detached  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_07  no commits  -  -  -$",
            r"^\.local/repo_bare_06  detached  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit  bare$",
            r"^\.local/repo_03  feature/feature-3  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_04  feature/feature-4  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_05  feature/feature-5  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_02  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/ign_10/repo_11  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_bare_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit  bare$",
        }
        stderr: { }
    );
}

mod sorting {
    use assert_cmd::prelude::*;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    fn git(dir: &Path, date: i64, args: &[&str]) {
        let date = format!("{date} +0000");
        let output = Command::new("git")
            .args(args)
            .current_dir(dir)
            .envs(crate::GIT_TEST_ENV)
            .envs([("GIT_AUTHOR_DATE", &date), ("GIT_COMMITTER_DATE", &date)])
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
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
        let root = std::env::temp_dir().join(format!("gitter-sort-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();
        let days_ago = |days: i64| now.as_secs() as i64 - days * 24 * 60 * 60;
        for (path, days, commits, bytes) in [
            ("a", 9, 10, 2_500_000),
            ("b", 10, 9, 300_000),
            ("sub/c", 400, 2, 10),
            ("none", 0, 0, 0),
        ] {
            let dir = root.join(path);
            fs::create_dir_all(&dir).unwrap();
            git(&dir, 0, &["init", "-q", "-b", "main"]);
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

    fn gitter(root: &Path, args: &[&str]) -> (Option<i32>, String, String) {
        let output = Command::cargo_bin("gitter")
            .unwrap()
            .current_dir(root)
            .envs(crate::GIT_TEST_ENV)
            .args(["ls", "-a", "never"])
            .args(args)
            .output()
            .unwrap();
        (
            output.status.code(),
            String::from_utf8(output.stdout).unwrap(),
            String::from_utf8(output.stderr).unwrap(),
        )
    }

    #[test]
    fn list_sorts_numbers_sizes_and_times_by_value() {
        let root = workspace("value");
        let names = |args: &[&str]| {
            let (status, out, err) = gitter(&root, &[&["-t", "{_name_}"], args].concat());
            assert_eq!((status, err.as_str()), (Some(0), ""), "{args:?}");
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
            ("", "a b none c"),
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
        let root = std::env::temp_dir().join(format!("gitter-sort-none-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let (status, out, err) = gitter(&root, &["-s", "tiem"]);
        assert_eq!((status, out.as_str()), (Some(1), ""));
        let expected = "\
error: invalid sort order: tiem
  tip: use a template such as `{_name_}`, or one of path, name, branch, author, language, remote, \
time, size, commits, ahead, behind, stash
";
        assert_eq!(err, expected);
        fs::remove_dir_all(root).unwrap();
    }
}
