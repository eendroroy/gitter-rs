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
        assert_eq!(run(&root, &["list", "-f", filter]), (2, String::new(), expected), "{filter}");
    }
    fs::remove_dir_all(root).unwrap();
}

/// Such as from a variable without a value. It must not select every repository.
#[test]
fn an_empty_filter_is_an_error() {
    let root = workspace("empty");
    fs::write(root.join(".gitter.meta.toml"), "version = 1\n").unwrap();
    let expected = "error: invalid filter: it is empty\n  tip: leave out --filter to select every \
                    repository\n";
    for filter in [&["-f", ""][..], &["-f="], &["--filter="], &["-f", "  "]] {
        for command in [&["exec", "echo", "hi"][..], &["status"], &["ls"], &["meta", "sync"]] {
            let args = [filter, command].concat();
            assert_eq!(run(&root, &args), (2, String::new(), expected.into()), "{args:?}");
        }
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
        &["-t", "{_nme_}", "-i", "never", "exec", "true"][..],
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
            "metafile new.toml has version 99, but this gitter supports up to 2".into(),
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

#[test]
fn a_value_taken_for_a_command_is_explained() {
    let root = workspace("value");
    let help = "\n\nFor more information, try '--help'.\n";
    let missing =
        |option: &str| format!("error: a value is required for '{option}' but none was supplied");
    let template = "--info-template <TEMPLATE>";
    for (args, option, value, written) in [
        // `b` is short for `bash`, which would take the rest.
        (&["-t", "b", "ls"][..], template, "b", "--info-template=b"),
        (&["--info-template", "b", "ls"], template, "b", "--info-template=b"),
        (&["-t", "a", "-t", "b", "ls"], template, "b", "--info-template=b"),
        // Without the explanation, these are errors of `list` and `script`.
        (&["-t", "list", "status"], template, "list", "--info-template=list"),
        (&["-C", "script"], "--pwd <DIRECTORY>", "script", "--pwd=script"),
    ] {
        let (status, out, err) = run(&root, args);
        let tip =
            format!("\n\n  tip: `{value}` is a command; to use it as the value, write `{written}`");
        assert_eq!((status, out.as_str()), (2, ""), "{args:?}");
        assert_eq!(err, format!("{}{tip}{help}", missing(option)), "{args:?}");
    }

    // The way in the tip works, and so does the value after the command.
    for args in [&["-t=b", "ls"][..], &["--info-template=b", "ls"], &["ls", "-t", "b"]] {
        assert_eq!(run(&root, args), (0, "b\n".into(), String::new()), "{args:?}");
    }

    // No tip where the value cannot be meant.
    for (args, error) in [
        (&["-t"][..], missing(template)),
        (&["-d", "ls"], missing("--max-depth <N>")),
        (&["-a", "ls"], missing("--align <WHEN>")),
        (&["-rs", "list", "ls"], missing("--sort <ORDER>") + "\n  [possible values: path, name,"),
        (&["-a", "no", "-t", "b", "ls"], "error: invalid value 'no' for '--align <WHEN>'".into()),
        (
            &["-t", "x", "-t", "y", "ls"],
            format!("error: the argument '{template}' cannot be used multiple times"),
        ),
        (&["-t", "x", "list", "--nope"], "error: unexpected argument '--nope' found".into()),
    ] {
        let (status, out, err) = run(&root, args);
        assert_eq!((status, out.as_str()), (2, ""), "{args:?}");
        assert!(err.starts_with(&error) && !err.contains("is a command"), "{args:?}: {err}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn mistyped_commands_do_not_run_in_every_repository() {
    let root = workspace("mistyped");
    for (args, command) in [
        (&["lst"][..], "list"),
        (&["lits", "--json"], "list"),
        (&["scritp", "task.sh"], "script"),
        (&["gti", "status"], "git"),
        (&["mta", "sync"], "meta"),
        (&["-n", "-j2", "exce", "true"], "exec"),
        (&["completoin"], "completion"),
    ] {
        let word = args.iter().find(|arg| !arg.starts_with('-')).unwrap();
        let expected = format!(
            "error: `{word}` is not a command of gitter or git\n  tip: did you mean `gitter {command}`? \
             `gitter git {word}` passes it to git anyway\n"
        );
        assert_eq!(run(&root, args), (2, String::new(), expected), "{args:?}");
    }
    for (args, problem, advice) in [
        (
            &["--dryrun", "status"][..],
            "unknown option --dryrun",
            "a similar option exists: `--dry-run`",
        ),
        (&["--jbos=3", "pull"], "unknown option --jbos", "a similar option exists: `--jobs`"),
        (
            &["--long"],
            "--long does not go before the command",
            "write it after the command: `gitter list --long`",
        ),
        (
            &["--shell", "bash", "script", "x"],
            "--shell does not go before the command",
            "write it after the command: `gitter script --shell`",
        ),
        (
            &["-n", "--no-checkout", "meta", "sync"],
            "--no-checkout does not go before the command",
            "write it after the command: `gitter meta sync --no-checkout`",
        ),
        (
            &["-l"],
            "-l does not go before the command",
            "write it after the command: `gitter list -l`",
        ),
        (
            &["--verbose", "ls"],
            "unknown option --verbose",
            "`gitter git --verbose` passes it to git anyway",
        ),
        (
            &["-r", "--tre=1", "ls"],
            "unknown option --tre",
            "`gitter git --tre` passes it to git anyway",
        ),
        (&["-x", "ls"], "unknown option -x", "`gitter git -x` passes it to git anyway"),
        (&["-rx", "ls"], "unknown option -rx", "`gitter git -rx` passes it to git anyway"),
    ] {
        let expected = format!("error: {problem}\n  tip: {advice}\n");
        assert_eq!(run(&root, args), (2, String::new(), expected), "{args:?}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn git_commands_are_not_taken_for_mistakes() {
    let root = workspace("not-mistyped");
    let shown = |args: &[&str]| {
        let (status, out, err) = run(&root, &[&["-i", "never", "-n"], args].concat());
        assert_eq!(status, 0, "{args:?}: {err}");
        out
    };
    for args in [
        &["status"][..],
        &["gc"],
        &["stauts"],
        &["--no-pager", "log"],
        &["--git-dir=.git", "status"],
        &["-p", "log"],
        &["-P", "log"],
        &["-v"],
        &["--exec-path"],
        &["--html-path"],
        &["--man-path"],
        &["--info-path"],
        &["--paginate", "log"],
        &["--bare", "log"],
        &["--work-tree=.", "status"],
        &["--namespace=x", "log"],
        &["--config-env=a.b=HOME", "log"],
        &["--no-replace-objects", "log"],
        &["--no-lazy-fetch", "log"],
        &["--no-optional-locks", "status"],
        &["--no-advice", "status"],
        &["--list-cmds=main"],
        &["--attr-source=HEAD", "log"],
        &["--literal-pathspecs", "log"],
        &["--glob-pathspecs", "log"],
        &["--noglob-pathspecs", "log"],
        &["--icase-pathspecs", "log"],
    ] {
        assert_eq!(shown(args), format!("$ git {}\n", args.join(" ")), "{args:?}");
    }
    // On purpose.
    assert_eq!(shown(&["git", "lst"]), "$ git lst\n");
    assert_eq!(shown(&["--", "lst"]), "$ git lst\n");
    assert_eq!(shown(&["git", "--jsn"]), "$ git --jsn\n");
    assert_eq!(shown(&["git", "--new", "log"]), "$ git --new log\n");
    assert_eq!(shown(&["--", "-x"]), "$ git -x\n");

    // An alias of git.
    let output = Command::cargo_bin("gitter")
        .unwrap()
        .current_dir(&root)
        .args(["-i", "never", "-n", "lst"])
        .envs([("GIT_CONFIG_COUNT", "1"), ("GIT_CONFIG_KEY_0", "alias.lst")])
        .env("GIT_CONFIG_VALUE_0", "status")
        .output()
        .unwrap();
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "$ git lst\n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn variables_set_defaults() {
    let root = std::env::temp_dir().join(format!("gitter-variables-{}", std::process::id()));
    for repo in ["b", "a", "libs/c"] {
        let init = Command::new("git").args(["init", "-q"]).arg(root.join(repo)).output();
        assert!(init.unwrap().status.success());
    }
    let run = |variables: &[(&str, &str)], args: &[&str]| {
        let mut command = Command::cargo_bin("gitter").unwrap();
        command.current_dir(&root).envs(variables.iter().copied()).args(args);
        let output = command.env_remove("CLICOLOR_FORCE").output().unwrap();
        (
            output.status.code().unwrap(),
            String::from_utf8(output.stdout).unwrap(),
            String::from_utf8(output.stderr).unwrap(),
        )
    };
    let shown = |variables: &[(&str, &str)], args: &[&str]| {
        let (status, out, err) = run(variables, args);
        assert_eq!((status, err.as_str()), (0, ""), "{variables:?} {args:?}");
        out.lines().collect::<Vec<_>>().join("|")
    };
    let template = ("GITTER_INFO_TEMPLATE", "{_repo_}  {_branch:c_}");
    assert_eq!(shown(&[template], &["ls"]), "./a       0|./b       0|./libs/c  0");
    let depth = ("GITTER_MAX_DEPTH", "1");
    assert_eq!(shown(&[template, depth], &["ls"]), "./a  0|./b  0");
    let narrow = [template, ("GITTER_ALIGN", "never"), ("GITTER_SORT", "{_nesting_}{_name_}")];
    assert_eq!(shown(&narrow, &["ls", "-r"]), "./libs/c  0|./b  0|./a  0");
    // Options come first, before and after the command.
    let expected = "./a|./b|./libs/c";
    for args in [&["-d2", "-t", "{_repo_}", "ls"][..], &["ls", "-d2", "-t", "{_repo_}"]] {
        assert_eq!(shown(&[template, depth], args), expected, "{args:?}");
    }
    // Without a value, a variable is not set.
    let empty = [("GITTER_MAX_DEPTH", ""), ("GITTER_SORT", ""), ("GITTER_ALIGN", "")];
    assert_eq!(shown(&empty, &["ls", "-t", "{_repo_}"]), expected);
    // Also with a command that has no use for them.
    assert_eq!(run(&[depth, template], &["meta", "init", "-n"]).0, 0);

    for (name, value) in [("GITTER_MAX_DEPTH", "deep"), ("GITTER_ALIGN", "maybe")] {
        let (status, out, err) = run(&[(name, value)], &["ls"]);
        assert_eq!((status, out.as_str()), (2, ""));
        assert!(err.contains(&format!("invalid value '{value}'")), "{err}");
        assert!(err.contains(&format!("the value may come from the variable {name}")), "{err}");
    }
    let (_, _, err) = run(&[], &["-d", "deep", "ls"]);
    assert!(!err.contains("variable"), "{err}");

    // A shell may load the completion when it starts, and help explains what is wrong.
    let invalid = [("GITTER_MAX_DEPTH", "deep"), ("GITTER_ALIGN", "maybe"), ("GITTER_SORT", "no")];
    for args in [
        &["completion", "bash"][..],
        &["--color", "never", "completion", "zsh"],
        &["help"],
        &["help", "list"],
        &["help", "filters"],
        &["ls", "--help"],
        &["-h"],
    ] {
        let (status, out, err) = run(&invalid, args);
        assert_eq!((status, err.as_str()), (0, ""), "{args:?}");
        assert_eq!(out, run(&[], args).1, "{args:?}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn mistyped_options_are_not_code() {
    let root = workspace("code");
    for command in ["bash", "exec"] {
        for (option, tip) in [
            ("--dryrun", "a similar argument exists: '--dry-run'"),
            ("-x", "to pass '-x' as a value, use '-- -x'"),
        ] {
            let (status, out, err) = run(&root, &[command, option, "true"]);
            assert_eq!((status, out.as_str()), (2, ""), "{command} {option}");
            assert!(err.contains(&format!("unexpected argument '{option}' found")), "{err}");
            assert!(err.contains(&format!("  tip: {tip}\n")), "{err}");
        }
    }
    // After the first word, everything is code.
    let code = |args: &[&str]| run(&root, &[&["--plain", "bash"], args].concat());
    assert_eq!(code(&["echo", "-n", "--dryrun", "-x"]), (0, "--dryrun -x".into(), String::new()));
    assert_eq!(code(&["-j2", "echo -n -q"]), (0, "-q".into(), String::new()));
    assert_eq!(code(&["--", "echo", "hi"]), (0, "hi\n".into(), String::new()));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_setting_option_of_git_gets_a_tip() {
    let root = workspace("setting");
    let tip = "  tip: for the option of git, write `gitter -- -c color.ui=never …`\n";
    for args in [
        &["-c", "color.ui=never", "status"][..],
        &["-ccolor.ui=never", "status"],
        &["git", "-c", "color.ui=never", "status"],
        &["-c", "color.ui=never", "git", "status"],
    ] {
        let (status, _, err) = run(&root, args);
        assert_eq!(status, 2, "{args:?}");
        assert!(err.contains(tip), "{args:?}: {err}");
    }
    for args in [&["-c", "neve", "status"][..], &["exec", "-c", "a=b", "true"], &["-d", "a=b"]] {
        let (status, _, err) = run(&root, args);
        assert_eq!(status, 2, "{args:?}");
        assert!(!err.contains("of git"), "{args:?}: {err}");
    }
    let args = ["-n", "-i", "never", "--", "-c", "color.ui=never", "status"];
    assert_eq!(run(&root, &args).1, "$ git -c color.ui=never status\n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn list_without_info_lines_rejects_their_options() {
    let root = workspace("formats");
    for format in ["--json", "--long"] {
        for (option, name) in [(["-t", "{_name_}"], "info-template"), (["-a", "never"], "align")] {
            let expected = format!(
                "error: `gitter list {format}` does not use --{name}\n  \
                 tip: it is for the lines about each repository, which are not shown\n"
            );
            for args in
                [[&["ls", format][..], &option].concat(), [&option, &["ls", format][..]].concat()]
            {
                assert_eq!(run(&root, &args), (2, String::new(), expected.clone()), "{args:?}");
            }
        }
        // A default is for all commands, so it is not a mistake here.
        let mut command = Command::cargo_bin("gitter").unwrap();
        command.current_dir(&root).args(["ls", format]);
        command.envs([("GITTER_INFO_TEMPLATE", "x"), ("GITTER_ALIGN", "never")]);
        assert!(command.output().unwrap().status.success(), "{format}");
    }
    let tree = run(&root, &["ls", "--tree", "-t", "{_name_}", "-a", "never"]);
    assert_eq!(tree, (0, ".\n└─ api  api\n".into(), String::new()));
    fs::remove_dir_all(root).unwrap();
}
