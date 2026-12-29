use crate::support::{git, git_command, gitter_command, init, stdout, temp_dir};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

struct Workspace(PathBuf);

impl Workspace {
    fn new() -> Self {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        Self(temp_dir(&format!("ignore-{id}")))
    }

    fn add_repo(&self, relative: &str) {
        let path = self.0.join(relative);
        init(&path);
        git(&path, &["commit", "-q", "--allow-empty", "-m", "init"]);
    }

    fn add_old_large_repo(&self, relative: &str) {
        let path = self.0.join(relative);
        init(&path);

        let mut seed = 0x1234_5678_u32;
        let contents: Vec<u8> = (0..2 * 1024 * 1024)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                seed as u8
            })
            .collect();
        fs::write(path.join("large.bin"), contents).unwrap();

        git(&path, &["add", "large.bin"]);
        let date = "2000-01-01T00:00:00Z";
        let mut commit = git_command(&path);
        commit.envs([("GIT_AUTHOR_DATE", date), ("GIT_COMMITTER_DATE", date)]);
        stdout(commit.args(["commit", "-q", "-m", "old large fixture"]));
    }

    fn list(&self) -> String {
        stdout(gitter_command(&self.0).args(["list", "-d", "5", "-a", "never"]))
    }

    fn list_template(&self, template: &str) -> String {
        let args = ["list", "-d", "5", "-a", "never", "--info-template", template];
        stdout(gitter_command(&self.0).args(args))
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn ignore_file_patterns_exclude_repositories_and_preserve_nonmatches() {
    let workspace = Workspace::new();
    for path in [
        "exact/repo",
        "prefix-one",
        "parent/repo",
        "parentish/repo",
        "parent-prefix-one/repo",
        "nested/skip-child/repo",
        "nested/keep-child/repo",
    ] {
        workspace.add_repo(path);
    }

    fs::write(
        workspace.0.join(".gitterignore"),
        "# exact path\n\nexact/repo\nprefix*\nparent/*\nparent-prefix*/*\n",
    )
    .unwrap();
    fs::write(workspace.0.join("nested/.gitterignore"), "skip*\n").unwrap();

    let output = workspace.list();
    for ignored in [
        "exact/repo",
        "prefix-one",
        "parent/repo",
        "parent-prefix-one/repo",
        "nested/skip-child/repo",
    ] {
        assert!(!output.contains(ignored), "unexpected ignored repository {ignored}:\n{output}");
    }
    for visible in ["parentish/repo", "nested/keep-child/repo"] {
        assert!(output.contains(visible), "expected repository {visible}:\n{output}");
    }
}

#[test]
fn ignore_file_takes_paths_as_they_are_shown() {
    let workspace = Workspace::new();
    for path in ["exact/repo", "prefix-one", "parent/repo", "kept", "sub/top", "top"] {
        workspace.add_repo(path);
    }
    // `./` alone names no repository, and `./kept` only the one at the top.
    let rules = "./exact/repo\n./prefix*\n./parent/*\n./\n./top\n";
    fs::write(workspace.0.join(".gitterignore"), rules).unwrap();
    assert_eq!(workspace.list_template("{_repo_}"), "./kept\n./sub/top\n");
}

/// The same rules as `.gitignore` for Git, and as `.gitterignore` for gitter, must leave out the same.
#[test]
fn patterns_mean_the_same_as_in_git() {
    let paths = [
        "api",
        "api-old",
        "apps/api",
        "apps/web",
        "apps/web/plugin",
        "archive/2024/x",
        "archive/y",
        ".hidden/a",
        "libs/a/api",
        "libs/keep",
        "libs/old1",
        "libs/old2",
        "libs/oldx",
        "#hash",
        "!bang",
        "with space",
        "mirror.git",
        "{{name}}",
        "a,b",
    ];
    let workspace = Workspace::new();
    paths.iter().for_each(|path| workspace.add_repo(path));
    // Without repositories in it, as Git does not look into those.
    let plain = Workspace::new();
    plain.add_repo(".");
    paths.iter().for_each(|path| fs::create_dir_all(plain.0.join(path)).unwrap());

    for (rules, nested) in [
        ("api", ""),
        ("/api", ""),
        ("api/", ""),
        ("apps/api", ""),
        ("apps/", ""),
        ("apps/*", ""),
        ("api*", ""),
        ("**/api", ""),
        ("libs/**/api", ""),
        ("archive/**", ""),
        ("libs/old?", ""),
        ("libs/old[0-9]", ""),
        ("libs/old[!0-9]", ""),
        ("*.git", ""),
        (".*", ""),
        ("*", ""),
        ("# api\n\n\\#hash\n\\!bang", ""),
        ("with space  ", ""),
        ("libs/*\n!libs/keep", ""),
        ("!libs/keep\nlibs/*", ""),
        ("libs/\n!libs/keep", ""),
        ("/*\n!/libs/", ""),
        ("/*\n!/libs/", "*\n!keep"),
        ("old*", "!old1"),
        ("{{name}}", ""),
        ("{a,b,api}\n\\{*", ""),
        ("", "/a\n/api"),
    ] {
        for (root, name) in [(&workspace.0, ".gitterignore"), (&plain.0, ".gitignore")] {
            fs::write(root.join(name), rules).unwrap();
            fs::write(root.join("libs").join(name), nested).unwrap();
        }
        let mut git = git_command(&plain.0);
        git.args(["-c", "core.excludesFile=", "check-ignore", "--"]);
        let output = git.args(paths.map(|path| format!("./{path}"))).output().unwrap();
        // 1 if nothing is ignored.
        assert!(matches!(output.status.code(), Some(0 | 1)), "{output:?}");
        let ignored = String::from_utf8(output.stdout).unwrap();
        let is_kept = |path: &&&str| !ignored.lines().any(|line| line[2..] == ***path);
        let mut expected: Vec<_> = paths.iter().filter(is_kept).collect();
        expected.sort();
        let shown = workspace.list_template("{_repo_}");
        let mut shown: Vec<_> = shown.lines().map(|line| line.trim_start_matches("./")).collect();
        shown.sort();
        assert_eq!(
            shown,
            expected.into_iter().copied().collect::<Vec<_>>(),
            "{rules:?} {nested:?}"
        );
    }
}

#[test]
fn the_workspace_itself_is_not_ignored_by_its_own_file() {
    let workspace = Workspace::new();
    workspace.add_repo(".");
    workspace.add_repo("api");
    fs::write(workspace.0.join(".gitterignore"), "*\n").unwrap();
    assert_eq!(workspace.list_template("x").lines().count(), 1);
}

#[test]
fn nothing_runs_if_the_ignore_file_cannot_be_used() {
    let workspace = Workspace::new();
    workspace.add_repo("api");
    let run = || {
        let output = gitter_command(&workspace.0).args(["exec", "echo", "ran"]).output().unwrap();
        assert_eq!((output.status.code(), output.stdout.as_slice()), (Some(1), &b""[..]));
        String::from_utf8(output.stderr).unwrap()
    };
    let file = workspace.0.join(".gitterignore");
    fs::write(&file, "# fine\nold[z-a]\n").unwrap();
    let error = run();
    assert!(error.starts_with("error: invalid pattern in "), "{error}");
    assert!(error.contains(".gitterignore, line 2: "), "{error}");

    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    assert!(run().starts_with("error: cannot read "));

    // Bytes that are not UTF-8 or a mark at the start do not hide the lines after them.
    fs::remove_dir(&file).unwrap();
    fs::write(&file, b"\xef\xbb\xbfapi\r\n\xff\nx\n").unwrap();
    assert_eq!(workspace.list_template("{_repo_}"), "");
}

#[test]
fn list_renders_old_commit_age_and_large_repository_size() {
    let workspace = Workspace::new();
    workspace.add_old_large_repo("aged/repository");

    let output = workspace.list_template("{_time:r_}|{_time:rc_}|{_size_}");
    let line = output.trim();
    let fields: Vec<_> = line.split('|').collect();
    assert_eq!(fields.len(), 3, "{output}");
    assert!(fields[0].trim().ends_with('y'), "{output}");
    assert!(fields[1].contains('y') && fields[1].contains("mo"), "{output}");
    assert!(fields[2].trim().ends_with('M') || fields[2].trim().ends_with('G'), "{output}");
}

#[test]
fn the_depth_is_the_same_for_bare_repositories() {
    let workspace = Workspace::new();
    for level in ["", "a/", "a/b/"] {
        workspace.add_repo(&format!("{level}normal"));
        git(&workspace.0, &["init", "-q", "--bare", &format!("{level}bare.git")]);
    }
    let list = |depth: &str| {
        let output = gitter_command(&workspace.0)
            .args(["ls", "-t", "{_repo_}", "-d", depth])
            .output()
            .unwrap();
        String::from_utf8(output.stdout).unwrap().lines().collect::<Vec<_>>().join(" ")
    };
    let levels = ["./bare.git ./normal", "./a/bare.git ./a/normal", "./a/b/bare.git ./a/b/normal"];
    for (depth, levels) in
        [("0", &levels[..0]), ("1", &levels[..1]), ("2", &levels[..2]), ("3", &levels)]
    {
        assert_eq!(list(depth), levels.join(" "), "{depth}");
    }
}
