use assert_cmd::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn workspace(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gitter-sec-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("ws")).unwrap();
    dir
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .envs(crate::GIT_TEST_ENV)
        .args(["-c", "commit.gpgsign=false", "-C"])
        .arg(dir)
        .args(args)
        .output()
        .unwrap()
        .status;
    assert!(status.success(), "git {:?}", args);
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
        if Command::new(bin).arg("--version").output().is_err() {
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
        assert!(String::from_utf8_lossy(&o.stderr).contains("Invalid metafile"), "{entry}");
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
    let installed = |shell: &str| Command::new(shell).arg("-c").arg("exit").output().is_ok();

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
