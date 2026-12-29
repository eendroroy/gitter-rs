use crate::support::{git, gitter_command_for, temp_dir};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

fn workspace(name: &str) -> PathBuf {
    let root = temp_dir(&format!("sec-{name}"));
    fs::create_dir(root.join("ws")).unwrap();
    root
}

fn gitter(dir: &Path, args: &[&str]) -> Output {
    gitter_command_for(dir).args(args).output().unwrap()
}

const SUMMARY: &str = "it's $(touch PWNED) `touch PWNED`; touch PWNED \"q\"  end";

fn hostile_repo(root: &Path) -> PathBuf {
    let repo = root.join("ws/repo");
    fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q"]);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", SUMMARY]);
    repo
}

#[test]
fn bash_placeholders_are_never_evaluated() {
    let root = workspace("bash");
    let repo = hostile_repo(&root);
    for code in [
        "echo {_commit:s_}",
        "echo \"{_commit:s_}\"",
        "echo '{_commit:s_}'",
        "echo \"$(echo \"{_commit:s_}\")\"",
        "# it's a comment\necho {_commit:s_}",
        "cat <<END\n{_commit:s_}\nEND",
    ] {
        let o = gitter(&root.join("ws"), &["-i", "never", "-c", "never", "bash", "--", code]);
        let stdout = String::from_utf8_lossy(&o.stdout);
        assert_eq!(stdout.trim_end(), SUMMARY, "{code}");
        assert!(!repo.join("PWNED").exists(), "{code} executed repository content");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn processed_scripts_never_evaluate_placeholders() {
    let root = workspace("script");
    let repo = hostile_repo(&root);
    let script = root.join("s.sh");
    fs::write(&script, "echo \"{_commit:s_}\"\n").unwrap();
    let path = script.to_str().unwrap();
    for shell in ["bash", "zsh", "fish", "powershell", "elvish"] {
        let bin = if shell == "powershell" { "pwsh" } else { shell };
        if !crate::installed(bin) {
            continue;
        }
        let o = gitter(
            &root.join("ws"),
            &["-i", "never", "-c", "never", "script", "-P", "-S", shell, path],
        );
        assert_eq!(String::from_utf8_lossy(&o.stdout).trim_end(), SUMMARY, "{shell}");
        assert!(!repo.join("PWNED").exists(), "{shell} executed repository content");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn meta_sync_rejects_unsafe_entries() {
    let root = workspace("meta");
    let ws = root.join("ws");
    for entry in [
        "path = \"../escaped\"\nurl = \"u\"",
        "path = \"a/../../escaped\"\nurl = \"u\"",
        "path = \"\"\nurl = \"u\"",
        "path = \"a/.git/hooks\"\nurl = \"u\"",
        "path = \".GIT\"\nurl = \"u\"",
        "path = \"a/.git. /hooks\"\nurl = \"u\"",
        "path = \"a/.git::$INDEX_ALLOCATION/hooks\"\nurl = \"u\"",
        "path = \"a/.g\u{200c}it/hooks\"\nurl = \"u\"",
        "path = \"a/GIT~1/hooks\"\nurl = \"u\"",
        "path = \"a\"\nurl = \"--upload-pack=touch PWNED\"",
        "path = \"a\"\nurl = \"u\"\nbranch = \"--force\"",
    ] {
        fs::write(ws.join(".gitter.meta.toml"), format!("version = 1\n[[repos]]\n{entry}\n"))
            .unwrap();
        let o = gitter(&ws, &["meta", "sync"]);
        assert!(!o.status.success(), "{entry} was accepted");
        assert!(String::from_utf8_lossy(&o.stderr).contains("invalid metafile"), "{entry}");
    }
    assert!(!root.join("escaped").exists());
    fs::remove_dir_all(root).unwrap();
}

/// Creates a repository to clone from, with the files that `fill` adds.
fn source(root: &Path, name: &str, fill: impl Fn(&Path)) -> String {
    let dir = root.join(name);
    fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q"]);
    fill(&dir);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "--allow-empty", "-m", "one"]);
    dir.to_str().unwrap().to_string()
}

fn write_metafile(ws: &Path, entries: &[(&str, &str)]) {
    let entry = |(path, url): &(&str, &str)| format!("[[repos]]\npath = '{path}'\nurl = '{url}'\n");
    let repos: String = entries.iter().map(entry).collect();
    fs::write(ws.join(".gitter.meta.toml"), format!("version = 1\n{repos}")).unwrap();
}

#[test]
fn metafile_paths_may_resemble_a_git_directory() {
    let root = workspace("names");
    let ws = root.join("ws");
    let paths = [".github", "a.git", "x/git", ".gitea/hooks", ".git-old"];
    write_metafile(&ws, &paths.map(|path| (path, "u")));
    let o = gitter(&ws, &["meta", "list"]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    fs::remove_dir_all(root).unwrap();
}

#[test]
#[cfg(unix)]
fn meta_never_clones_through_a_symlink() {
    use std::os::unix::fs::symlink;

    let root = workspace("symlink");
    let ws = root.join("ws");
    fs::create_dir_all(root.join("empty")).unwrap();
    let links = source(&root, "links", |dir| {
        symlink("../..", dir.join("out")).unwrap();
        symlink("../../empty", dir.join("leaf")).unwrap();
        symlink("../../missing", dir.join("dangling")).unwrap();
        symlink("inner", dir.join("within")).unwrap();
        fs::create_dir(dir.join("inner")).unwrap();
        fs::write(dir.join("inner/file"), "").unwrap();
    });
    let plain = source(&root, "plain", |_| {});

    // The entries inside `a` come first, and still have to wait for it.
    write_metafile(
        &ws,
        &[
            ("a/out/escaped", &plain),
            ("a/leaf", &plain),
            ("a/dangling", &plain),
            ("a/within/x", &plain),
            ("a/inner/fine", &plain),
            ("a", &links),
        ],
    );
    let o = gitter(&ws, &["meta", "sync"]);
    let stdout = String::from_utf8_lossy(&o.stdout);
    assert!(!o.status.success());
    assert_eq!(stdout.matches("is a symbolic link").count(), 4, "{stdout}");
    assert!(ws.join("a/inner/fine/.git").exists(), "{stdout}");

    // Now that `a` is there, a dry run can tell the same.
    let o = gitter(&ws, &["meta", "sync", "--dry-run"]);
    let stdout = String::from_utf8_lossy(&o.stdout);
    assert!(!o.status.success());
    assert_eq!(stdout.matches("is a symbolic link").count(), 4, "{stdout}");

    let add = ["meta", "add", &plain, "--path", "a/out", "--name", "added", "--clone"];
    let metafile = fs::read(ws.join(".gitter.meta.toml")).unwrap();
    let o = gitter(&ws, &[&add[..], &["--dry-run"]].concat());
    assert!(String::from_utf8_lossy(&o.stderr).contains("is a symbolic link"));
    assert_eq!(fs::read(ws.join(".gitter.meta.toml")).unwrap(), metafile);
    let o = gitter(&ws, &add);
    assert!(String::from_utf8_lossy(&o.stderr).contains("is a symbolic link"));

    for escaped in ["escaped", "added", "empty/.git", "missing", "ws/a/inner/x"] {
        assert!(!root.join(escaped).exists(), "{escaped}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn meta_never_clones_into_a_git_directory() {
    let root = workspace("hooks");
    let ws = root.join("ws");
    let hook = source(&root, "hook", |dir| fs::write(dir.join("post-checkout"), "").unwrap());
    // An empty template, so that `hooks` is missing and git itself would accept the clone.
    git(&ws, &["init", "-q", "--bare", "--template=", "mirror"]);
    write_metafile(&ws, &[("mirror/hooks", &hook)]);

    let o = gitter(&ws, &["meta", "sync"]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stdout).contains("is a git directory"));
    assert!(!ws.join("mirror/hooks").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn exec_never_evaluates_placeholders_in_shell_code() {
    let root = workspace("exec");
    let repo = hostile_repo(&root);
    let run = |args: &[&str]| {
        let o = gitter(
            &root.join("ws"),
            &[&["-i", "never", "-c", "never", "exec", "--"][..], args].concat(),
        );
        assert!(!repo.join("PWNED").exists(), "{args:?} executed repository content");
        let stderr = String::from_utf8_lossy(&o.stderr);
        (String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"), format!("{args:?}: {stderr}"))
    };
    let installed = crate::installed;

    let code = "echo {_commit:s_}";
    for shell in ["sh", "/bin/sh", "bash", "dash", "ksh", "zsh"] {
        if !installed(shell) {
            continue;
        }
        for options in [
            &["-c"][..],
            &["-ec"],
            &["-c", "-e"],
            &["-ec", "--"],
            &["-eo", "errexit", "-c"],
            &["-c", "-o", "errexit"],
        ] {
            let (stdout, context) = run(&[&[shell][..], options, &[code]].concat());
            assert_eq!(stdout.trim_end(), SUMMARY, "{context}");
        }
        // What follows the code is data and stays a plain value.
        let (stdout, context) =
            run(&[shell, "-c", "echo \"$1\" '{_name_}'", "{_name_}", "{_commit:s_}"]);
        assert_eq!(stdout.trim_end(), format!("{SUMMARY} repo"), "{context}");
    }
    for (shell, options) in [
        ("bash", &["-norc", "-c"][..]),
        ("bash", &["--noprofile", "--rcfile", "x", "-c"]),
        ("bash", &["-O", "extglob", "-c"]),
        ("zsh", &["-oerrexit", "-c"]),
        ("zsh", &["--emulate", "sh", "-c"]),
        ("tcsh", &["-fc"]),
        ("fish", &["-c"]),
        ("fish", &["-Nc"]),
        ("fish", &["--command"]),
        ("fish", &["-f", "qmark-noglob", "-C", "true {_commit:s_}", "-c"]),
        ("elvish", &["-c"]),
        ("elvish", &["-norc", "-c"]),
        ("pwsh", &["-NoProfile", "-Command"]),
        ("pwsh", &["-c", "Write-Output"]),
    ] {
        if !installed(shell) {
            continue;
        }
        let code = if options.contains(&"Write-Output") { "{_commit:s_}" } else { code };
        let (stdout, context) = run(&[&[shell][..], options, &[code]].concat());
        assert_eq!(stdout.trim_end(), SUMMARY, "{context}");
    }
    if installed("fish") {
        let (stdout, context) = run(&["fish", "--command=echo {_commit:s_}"]);
        assert_eq!(stdout.trim_end(), SUMMARY, "{context}");
    }
    // PowerShell joins the arguments, so quotes and comments can span them.
    if installed("pwsh") {
        for (code, expected) in [
            (
                &["Write-Output", "'it''s", "{_commit:s_} x'", "{_name_}"][..],
                "it's SUMMARY x\nrepo",
            ),
            (&["Write-Output", "\"a", "{_commit:s_}", "b\""], "a SUMMARY b"),
            (&["Write-Output 'a' #", "don't", "\nWrite-Output {_name_}"], "a\nrepo"),
            (&["Write-Output {_name_}", "#don't {_name_}"], "repo"),
        ] {
            let (stdout, context) = run(&[&["pwsh", "-NoProfile", "-c"][..], code].concat());
            assert_eq!(stdout.trim_end(), expected.replace("SUMMARY", SUMMARY), "{context}");
        }
    }
    // Arguments of a script are data, whatever they look like.
    if installed("bash") {
        fs::write(root.join("args.sh"), "echo \"$2\"").unwrap();
        let script = root.join("args.sh");
        let (stdout, context) =
            run(&["bash", "-e", script.to_str().unwrap(), "-c", "{_commit:s_}"]);
        assert_eq!(stdout.trim_end(), SUMMARY, "{context}");
    }
    fs::remove_dir_all(root).unwrap();
}

/// Options of git can run programs, so the metafile has only fixed words for how to clone.
#[test]
fn metafile_cannot_pass_options_to_clone() {
    let root = workspace("clone-words");
    let ws = root.join("ws");
    let url = source(&root, "source", |_| {});
    for word in
        ["--upload-pack=touch PWNED;", "blobless --upload-pack=x", "Blobless", "", "blob:none"]
    {
        let entry = format!("[[repos]]\npath = 'repo'\nurl = '{url}'\nclone = '{word}'\n");
        fs::write(ws.join(".gitter.meta.toml"), format!("version = 3\n{entry}")).unwrap();
        let o = gitter(&ws, &["meta", "sync"]);
        assert_eq!(o.status.code(), Some(1), "{word:?}");
        let stderr = String::from_utf8_lossy(&o.stderr);
        assert!(stderr.contains("expected `blobless` or `shallow`"), "{stderr}");
        assert!(!ws.join("repo").exists() && !ws.join("PWNED").exists(), "{word:?}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_list_of_repositories_is_checked_like_single_ones() {
    let root = workspace("list");
    let ws = root.join("ws");
    let list = root.join("list");
    for line in [
        "--upload-pack=touch${IFS}PWNED repo",
        "https://x.y/z ../outside",
        "https://x.y/z libs/.git/hooks",
        "https://x.y/z\x1b[2J",
        "https://x.y/z a\rb",
    ] {
        fs::write(&list, format!("https://x.y/fine\n{line}\n")).unwrap();
        let mut command = gitter_command_for(&ws);
        command.args(["meta", "add", "-"]).stdin(fs::File::open(&list).unwrap());
        let o = command.output().unwrap();
        assert_eq!(o.status.code(), Some(1), "{line:?}");
        let stderr = String::from_utf8_lossy(&o.stderr);
        assert!(stderr.contains("\n  line 2: ") && !stderr.contains('\x1b'), "{stderr:?}");
        assert!(!ws.join(".gitter.meta.toml").exists(), "{line:?}");
    }
    fs::remove_dir_all(root).unwrap();
}

/// Clears the screen, and hides what comes after it.
const CLEAR: &str = "\u{1b}[2J\u{1b}[8m";
const CLEAR_SHOWN: &str = "\\u{1b}[2J\\u{1b}[8m";

/// With color, as in a terminal, because without it all escape codes are taken out. `gitter` itself
/// uses only those that end in `m`, and never the one that hides text.
fn colored(ws: &Path, args: &[&str]) -> (String, String) {
    let output = gitter(ws, &[&["--color", "always"], args].concat());
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    let (out, err) = (text(&output.stdout), text(&output.stderr));
    for text in [&out, &err] {
        assert!(!text.contains("\u{1b}[2J") && !text.contains("\u{1b}[8m"), "{args:?}: {text:?}");
        assert!(!text.contains(['\u{7}', '\r']), "{args:?}: {text:?}");
    }
    (out, err)
}

fn plain(ws: &Path, args: &[&str]) -> String {
    String::from_utf8(gitter(ws, args).stdout).unwrap()
}

#[test]
#[cfg(unix)]
fn details_of_a_repository_cannot_control_the_terminal() {
    let root = workspace("controls");
    let ws = root.join("ws");
    let repo = ws.join(format!("a{CLEAR}\nb/c{CLEAR}"));
    fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    let (name, email) = (format!("user.name=x{CLEAR}y"), format!("user.email=x{CLEAR}y"));
    let message = format!("one{CLEAR}\u{7} two");
    git(&repo, &["-c", &name, "-c", &email, "commit", "-q", "--allow-empty", "-m", &message]);
    let url = format!("https://example.com/{CLEAR}.git");
    git(&repo, &["remote", "add", "origin", &url]);
    git(&repo, &["config", "remote.origin.pushurl", &format!("{url}/push")]);
    git(&repo, &["config", "user.name", &format!("u{CLEAR}v")]);

    let shown_repo = format!("a{CLEAR_SHOWN}\\nb/c{CLEAR_SHOWN}");
    let (out, _) = colored(&ws, &["ls", "--long"]);
    for part in [&format!("one{CLEAR_SHOWN}\\u{{7}} two"), &format!("u{CLEAR_SHOWN}v"), "path"] {
        assert!(out.contains(part), "{part}: {out}");
    }
    let out = plain(&ws, &["ls", "-t", "{_repo_}|{_path:r_}|{_name_}"]);
    assert_eq!(
        out,
        format!(
            "./{shown_repo}|{}|c{CLEAR_SHOWN}\n",
            &shown_repo[..shown_repo.rfind('/').unwrap() + 1]
        )
    );

    for args in [
        &[
            "ls",
            "-t",
            "{_commit:s_} {_author:n_} {_author:e_} {_remote:f_} {_remote:p_} {_path:a_}",
        ][..],
        &["ls", "-t", "{_user:n_} {_branch:n_} {_upstream_}"],
        &["ls", "--tree"],
        &["exec", "true"],
        &["exec", "false"],
        &["exec", "-n", "echo", "{_commit:s_}"],
        &["tidy"],
        &["ls", "--fetch", "-f", "active:<1d"],
        &["meta", "dump"],
    ] {
        colored(&ws, args);
    }

    // Commands, filters and JSON get the real values.
    let (out, _) = colored(&ws, &["ls", "--json"]);
    let json: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(json[0]["name"], format!("c{CLEAR}"));
    let printed = gitter(&ws, &["exec", "--plain", "printf", "%s", "{_name_}"]).stdout;
    assert_eq!(String::from_utf8(printed).unwrap(), format!("c{CLEAR}"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
#[cfg(unix)]
fn columns_line_up_next_to_escaped_text() {
    let root = workspace("controls-width");
    let ws = root.join("ws");
    for name in ["a\u{1b}b", "long-enough"] {
        fs::create_dir(ws.join(name)).unwrap();
        git(&ws.join(name), &["init", "-q", "-b", "main"]);
    }
    let output = gitter(&ws, &["ls", "-t", "{_name_} {_branch:n_}"]);
    let out = String::from_utf8(output.stdout).unwrap();
    assert_eq!(out, "a\\u{1b}b    no commits\nlong-enough no commits\n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_metafile_cannot_control_the_terminal() {
    let root = workspace("controls-metafile");
    let ws = root.join("ws");
    let toml = "\\u001b[2J\\u001b[8m";
    for (name, entry) in [
        ("path", format!("path = \"a{toml}\"\nurl = \"x\"")),
        ("url", format!("path = \"a\"\nurl = \"x{toml}\"")),
        ("branch", format!("path = \"a\"\nurl = \"x\"\nbranch = \"x{toml}\"")),
        ("path", "path = \"a\\nb\"\nurl = \"x\"".to_string()),
    ] {
        fs::write(ws.join(".gitter.meta.toml"), format!("version = 1\n[[repos]]\n{entry}\n"))
            .unwrap();
        for command in ["list", "status", "sync"] {
            assert_eq!(gitter(&ws, &["meta", command]).status.code(), Some(1));
            let (out, err) = colored(&ws, &["meta", command]);
            let problem = format!("{name} \"");
            assert!(out.is_empty() && err.contains(&problem), "{command} {entry}: {err}");
            assert!(err.contains("must not have control characters"), "{command} {entry}: {err}");
        }
    }
    // The error of the parser quotes the line.
    fs::write(ws.join(".gitter.meta.toml"), format!("version = 1\nx = \"{CLEAR}\"\n")).unwrap();
    let (_, err) = colored(&ws, &["meta", "list"]);
    assert!(err.contains("invalid metafile") && err.contains(CLEAR_SHOWN), "{err}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn meta_dump_never_writes_what_cannot_be_read_again() {
    let root = workspace("controls-dump");
    let ws = root.join("ws");
    for (name, url) in
        [("bad", format!("x{CLEAR}")), ("good", "x".to_string()), ("option", "--x".into())]
    {
        fs::create_dir(ws.join(name)).unwrap();
        git(&ws.join(name), &["init", "-q"]);
        git(&ws.join(name), &["config", "remote.origin.url", &url]);
    }
    let out = plain(&ws, &["meta", "dump"]);
    assert!(out.contains("skipped  ./bad     url \"x\\u{1b}[2J"), "{out}");
    assert!(out.contains("skipped  ./option  url \"--x\" must not start with '-'"), "{out}");
    let output = gitter(&ws, &["meta", "list"]);
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "./good  -  x\n");
    fs::remove_dir_all(root).unwrap();
}
