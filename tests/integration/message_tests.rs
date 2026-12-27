use assert_cmd::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A directory with the repository `api`, which has no commits, and nothing in `none`.
fn workspace(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("gitter-msg-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("none")).unwrap();
    let api = root.join("api");
    let init = Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .arg(&api)
        .output()
        .unwrap();
    assert!(init.status.success());
    root
}

/// Exit code, stdout and stderr of a run in `dir`.
fn run(dir: &Path, args: &[&str]) -> (i32, String, String) {
    let mut command = Command::cargo_bin("gitter").unwrap();
    let output = command
        .current_dir(dir)
        .args(args)
        .env_remove("CLICOLOR_FORCE")
        .output()
        .unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

#[test]
fn nothing_found_is_said_and_is_not_an_error() {
    let root = workspace("none");
    let commands =
        [&["list"][..], &["status"], &["exec", "true"], &["bash", "true"], &["--dry-run", "pull"]];
    for command in commands {
        let none = [&["-C", "none"], command].concat();
        let note = "No repositories found in none (--max-depth 2).\n";
        assert_eq!(run(&root, &none), (0, String::new(), note.into()), "{none:?}");

        let here = [&["-d", "1"], command].concat();
        let note = "No repositories found in the current directory (--max-depth 1).\n";
        assert_eq!(run(&root.join("none"), &here), (0, String::new(), note.into()), "{here:?}");

        let filtered = [&["-f", "name:web"], command].concat();
        let note = "No repositories match the filter (1 found).\n";
        assert_eq!(run(&root, &filtered), (0, String::new(), note.into()), "{filtered:?}");
    }

    let json = run(&root, &["list", "--json", "-f", "name:web"]);
    assert_eq!(json, (0, "[]\n".into(), String::new()));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn filter_errors_show_what_was_typed() {
    let root = workspace("filter");
    for (filter, error) in [
        ("name:api (", "expected `&&` or `||` but found `(`"),
        ("name:api name:web", "expected `&&` or `||` but found `name:web`"),
        ("name:api & | name:web", "expected a clause such as `name:api` but found `|`"),
        ("name:api && || name:web", "expected a clause such as `name:api` but found `||`"),
        ("name:api ||", "expected a clause such as `name:api` at the end"),
        ("(name:api", "expected `)` at the end"),
        ("(name:api name:web)", "expected `)` but found `name:web`"),
        ("api", "`api` has no prefix, as in `name:api`"),
        ("nme:api", "unknown prefix `nme:`"),
        ("ahead:many", "`ahead:many` has an invalid value"),
        ("name:\"my api", "missing closing quote in name:\"my api"),
    ] {
        let expected =
            format!("error: invalid filter: {error}\n  tip: see `gitter help filters`\n");
        assert_eq!(run(&root, &["list", "-f", filter]), (1, String::new(), expected), "{filter}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn unknown_placeholders_in_templates_are_warned_about() {
    let root = workspace("tags");
    let tip = "\n  tip: see `gitter help placeholders`\n";

    let template = "{_name_} {_nme_} {_Name_} {_nme_} {_hash:8_} {_hash:x_}";
    let (code, _, err) = run(&root, &["list", "-t", template]);
    let tags = "{_nme_}, {_Name_}, {_hash:x_}";
    assert_eq!(err, format!("warning: unknown placeholders {tags} in --info-template{tip}"));
    assert_eq!(code, 0);

    let (_, _, err) = run(&root, &["-t", "{_nme_}", "exec", "true"]);
    assert_eq!(err, format!("warning: unknown placeholder {{_nme_}} in --info-template{tip}"));
    let (_, _, err) = run(&root, &["list", "-s", "{_nme_}"]);
    assert_eq!(err, format!("warning: unknown placeholder {{_nme_}} in --sort{tip}"));

    // Not shown, or possibly meant as it is.
    for args in [
        &["-t", "{_nme_}", "list", "--json"][..],
        &["-t", "{_nme_}", "-i", "never", "exec", "true"],
        &["exec", "echo", "{_nme_}"],
        &["list"],
    ] {
        assert_eq!(run(&root, args).2, "", "{args:?}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
#[cfg(unix)]
fn errors_name_the_problem_and_what_to_do() {
    let root = workspace("errors");
    fs::write(root.join("new.toml"), "version = 99\n").unwrap();
    fs::write(root.join("bad.toml"), "garbage").unwrap();
    let missing = "No such file or directory";
    for (args, error) in [
        (&["-C", "nowhere", "list"][..], format!("cannot open directory nowhere: {missing}")),
        (&["-C", "nowhere", "meta", "dump"], format!("cannot open directory nowhere: {missing}")),
        (&["script", "nope.sh"], format!("cannot read script nope.sh: {missing}")),
        (&["script", "-P", "nope.sh"], format!("cannot read script nope.sh: {missing}")),
        (
            &["meta"],
            "no metafile at .gitter.meta.toml\n  \
             tip: create one with `gitter meta init` or `gitter meta dump`"
                .into(),
        ),
        (
            &["meta", "list", "--file", "new.toml"],
            "metafile new.toml has version 99, but this gitter supports up to 1".into(),
        ),
        (
            &["meta", "init", "--file", "bad.toml"],
            "bad.toml already exists\n  tip: overwrite it with --force".into(),
        ),
        (
            &["meta", "init", "--file", "no/x.toml"],
            format!("cannot write metafile no/x.toml: {missing}"),
        ),
        (
            &["meta", "add", ".git"],
            "the url has no repository name\n  tip: give one with --name".into(),
        ),
    ] {
        assert_eq!(run(&root, args), (1, String::new(), format!("error: {error}\n")), "{args:?}");
    }

    let (code, _, err) = run(&root, &["meta", "list", "--file", "bad.toml"]);
    assert_eq!(code, 1);
    assert!(err.starts_with("error: invalid metafile bad.toml: "), "{err}");
    assert!(!err.ends_with("\n\n"), "{err:?}");
    fs::remove_dir_all(root).unwrap();
}
