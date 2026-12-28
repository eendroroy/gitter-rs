//! What is printed around the commands that run in each repository.
#![cfg(unix)]

use assert_cmd::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A workspace with the repositories `apps/web`, `libs/api` and `tool`, all without commits.
fn workspace(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("gitter-run-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for repo in ["apps/web", "libs/api", "tool"] {
        let dir = root.join(repo);
        fs::create_dir_all(&dir).unwrap();
        let init = Command::new("git")
            .args(["init", "-q", "-b", "main"])
            .arg(&dir)
            .output()
            .unwrap();
        assert!(init.status.success());
    }
    root
}

/// Exit code, stdout and stderr, with only the name of a repository in its info line.
fn run(root: &Path, args: &[&str]) -> (i32, String, String) {
    let mut command = Command::cargo_bin("gitter").unwrap();
    command.current_dir(root).args(["-t", "{_repo_}"]);
    if !args.contains(&"-a") {
        command.args(["-a", "never"]);
    }
    let output = command.args(args).env_remove("CLICOLOR_FORCE").output().unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

#[test]
fn whole_output_of_a_clean_run() {
    let root = workspace("clean");
    let out = "\
./tool
$ echo 'in tool'
in tool

./apps/web
$ echo 'in web'
in web

./libs/api
$ echo 'in api'
in api
";
    assert_eq!(run(&root, &["exec", "echo", "in {_name_}"]), (0, out.into(), String::new()));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn whole_output_of_a_run_with_failures() {
    let root = workspace("failures");
    let code = "case {_name_} in web) exit 3;; api) kill -9 $$;; esac";
    let show = |name| format!("$ sh -c 'case {name} in web) exit 3;; api) kill -9 $$;; esac'\n");
    let out = format!(
        "./tool\n{}\n./apps/web\n{}\n./libs/api\n{}",
        show("tool"),
        show("web"),
        show("api")
    );
    let err = "
failed  ./apps/web  exit status 3
failed  ./libs/api  signal 9 (SIGKILL)
1 ok, 2 failed
";
    assert_eq!(run(&root, &["exec", "sh", "-c", code]), (1, out, err.into()));

    let program = "gitter-no-such-program";
    let (status, _, err) = run(&root, &["-f", "name:tool", "exec", program]);
    let expected = "\nfailed  ./tool  not started: No such file or directory\n1 failed\n";
    assert_eq!((status, err.as_str()), (1, expected));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn failed_repositories_line_up_unless_told_otherwise() {
    let root = workspace("align");
    let args = ["-i", "never", "-c", "never", "exec", "false"];
    let aligned = run(&root, &[&["-a", "always"], &args[..]].concat());
    let rows = "\
failed  ./tool      exit status 1
failed  ./apps/web  exit status 1
failed  ./libs/api  exit status 1
3 failed
";
    // Without info lines and commands, there is nothing to separate.
    assert_eq!(aligned, (1, String::new(), rows.into()));

    let plain = rows.replace("./tool      ", "./tool  ");
    assert_eq!(run(&root, &args), (1, String::new(), plain));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn output_without_a_final_newline_does_not_run_into_the_next_repository() {
    let root = workspace("newline");
    let (_, out, _) = run(&root, &["-c", "never", "exec", "printf", "hi"]);
    assert_eq!(out, "./tool\nhi\n./apps/web\nhi\n./libs/api\nhi");

    let (_, out, _) = run(&root, &["-i", "never", "exec", "printf", "hi"]);
    assert_eq!(out, "$ printf hi\nhi\n$ printf hi\nhi\n$ printf hi\nhi");

    // With both hidden, stdout holds what the commands print and nothing else.
    let (_, out, _) = run(&root, &["-i", "never", "-c", "never", "exec", "printf", "hi"]);
    assert_eq!(out, "hihihi");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn quiet_and_dry_runs_have_no_empty_lines() {
    let root = workspace("quiet");
    let out = "./tool\n$ echo hi\n./apps/web\n$ echo hi\n./libs/api\n$ echo hi\n";
    assert_eq!(run(&root, &["-q", "exec", "echo", "hi"]), (0, out.into(), String::new()));

    let total = "3 repositories (dry run, nothing run)\n";
    assert_eq!(run(&root, &["-n", "exec", "echo", "hi"]), (0, out.into(), total.into()));

    let one = "1 repository (dry run, nothing run)\n";
    let out = "./tool\n$ git pull\n";
    assert_eq!(run(&root, &["-n", "-f", "name:tool", "pull"]), (0, out.into(), one.into()));

    let (_, _, err) = run(&root, &["-q", "exec", "false"]);
    assert!(err.starts_with("failed  ./tool  "), "{err}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn shown_commands_can_be_pasted_into_a_shell() {
    let root = workspace("paste");
    fs::write(root.join("my script.sh"), "echo ran\n").unwrap();
    let only = ["-f", "name:tool", "-i", "never"];
    let odd = ["two words", "", "it's", "it's $HOME", "a\"b", "*", "a;b", "~", "#1", "a\\b", "\n"];

    let printf = [&["exec", "printf", "[%s]"], &odd[..]].concat();
    for (command, expected) in [
        (&printf[..], odd.map(|arg| format!("[{arg}]")).concat()),
        (&["bash", "echo \"it's {_name_}\" | tr a-z A-Z"], "IT'S TOOL\n".to_string()),
        (&["script", "-S", "bash", "my script.sh"], "ran\n".to_string()),
    ] {
        let (_, shown, _) = run(&root, &[&only[..], &["-n"], command].concat());
        let line = shown.strip_prefix("$ ").unwrap();
        let pasted = Command::new("sh").args(["-c", line]).output().unwrap();
        assert_eq!(String::from_utf8(pasted.stdout).unwrap(), expected, "{line}");
        assert_eq!(run(&root, &[&only[..], &["-c", "never"], command].concat()).1, expected);
    }

    let (_, shown, _) = run(&root, &[&only[..], &["-n", "commit", "-m", "two words"]].concat());
    assert_eq!(shown, "$ git commit -m 'two words'\n");
    let filled = [&only[..], &["-n", "script", "-S", "bash", "-P", "my script.sh"]].concat();
    let (_, shown, _) = run(&root, &filled);
    assert!(shown.ends_with("/my script.sh' # with placeholders filled in\n"), "{shown}");
    fs::remove_dir_all(root).unwrap();
}

/// What `run` returns for `args` without and with `--jobs`.
fn one_and_many(root: &Path, jobs: &str, args: &[&str]) -> [(i32, String, String); 2] {
    [run(root, args), run(root, &[&["-j", jobs], args].concat())]
}

#[test]
fn jobs_run_at_the_same_time_but_print_in_order() {
    let root = workspace("jobs");
    // Each one waits for the others to have started, and the first ends last.
    let code = "touch $ROOT/{_name_}.on; for i in $(seq 100); do \
        set -- $(find $ROOT -maxdepth 1 -name '*.on'); [ $# = 3 ] && break; sleep 0.1; done; \
        [ {_name_} = tool ] && sleep 0.5; echo {_name_} saw $#";
    let code = code.replace("$ROOT", &format!("'{}'", root.display()));
    let args = ["-i", "never", "-c", "never", "-j3", "bash", &code];
    let out = "tool saw 3\nweb saw 3\napi saw 3\n";
    assert_eq!(run(&root, &args), (0, out.into(), String::new()));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn no_more_than_the_given_number_of_jobs_run_at_once() {
    let root = workspace("limit");
    let code = format!(
        "d='{}/{{_name_}}.on'; mkdir $d; sleep 0.3; ls -d '{0}'/*.on | wc -l; rmdir $d",
        root.display()
    );
    let (status, out, _) = run(&root, &["-i", "never", "-c", "never", "-j2", "bash", &code]);
    let counts: Vec<usize> = out.lines().map(|line| line.trim().parse().unwrap()).collect();
    assert_eq!((status, counts.len()), (0, 3), "{out}");
    assert!(counts.iter().all(|&count| count <= 2), "{counts:?}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn jobs_do_not_change_what_is_printed() {
    let root = workspace("jobs-output");
    fs::write(root.join("show.sh"), "echo '{_name_}'\n").unwrap();
    let mixed = "echo out {_name_}; echo err {_name_} >&2; case {_name_} in web) exit 3;; esac";
    for args in [
        &["bash", mixed][..],
        &["-q", "bash", mixed],
        &["-i", "never", "-c", "never", "bash", mixed],
        &["-c", "never", "exec", "printf", "no newline"],
        &["exec", "gitter-no-such-program"],
        &["status", "--short", "--branch"],
        &["script", "-S", "bash", "-P", "show.sh"],
        &["-n", "exec", "touch", "made"],
        &["-f", "name:nothing", "exec", "echo"],
    ] {
        let [one, many] = one_and_many(&root, "3", args);
        assert_eq!(one, many, "{args:?}");
    }
    assert!(!root.join("tool/made").exists());

    // More than a pipe holds, on both streams at once.
    let long = "yes out | head -c 300000; yes err | head -c 300000 >&2";
    let [one, many] = one_and_many(&root, "2", &["bash", long]);
    assert!(one == many && many.1.len() > 900_000 && many.2.len() == 900_000);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn jobs_keep_errors_next_to_the_output_they_belong_to() {
    let root = workspace("jobs-streams");
    let code = "echo 1 {_name_}; sleep 0.3; echo 2 {_name_} >&2; sleep 0.3; echo 3 {_name_}";
    let log = fs::File::create(root.join("log")).unwrap();
    let status = Command::cargo_bin("gitter")
        .unwrap()
        .current_dir(&root)
        .args(["-i", "never", "-c", "never", "-j3", "bash", code])
        .stdout(log.try_clone().unwrap())
        .stderr(log)
        .status()
        .unwrap();
    assert!(status.success());
    let expected = ["tool", "web", "api"].map(|name| format!("1 {name}\n2 {name}\n3 {name}\n"));
    assert_eq!(fs::read_to_string(root.join("log")).unwrap(), expected.concat());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn jobs_get_no_input() {
    let root = workspace("jobs-input");
    fs::write(root.join("input"), "typed\n").unwrap();
    for (jobs, expected) in [("1", "typed\n"), ("2", "")] {
        let output = Command::cargo_bin("gitter")
            .unwrap()
            .current_dir(&root)
            .args(["-i", "never", "-c", "never", "-j", jobs, "exec", "cat"])
            .stdin(fs::File::open(root.join("input")).unwrap())
            .output()
            .unwrap();
        assert_eq!(String::from_utf8(output.stdout).unwrap(), expected, "-j {jobs}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn jobs_go_before_the_command_or_right_after_it() {
    let root = workspace("jobs-place");
    let only = ["-f", "name:tool", "-i", "never", "-c", "never"];
    for (args, expected) in [
        (&["-j2", "exec", "echo", "x"][..], "x\n"),
        (&["exec", "--jobs", "2", "echo", "x"], "x\n"),
        (&["exec", "echo", "-j2", "--jobs"], "-j2 --jobs\n"),
        (&["-n", "fetch", "-j2"], "$ git fetch -j2\n"),
        (&["-n", "git", "-j2", "fetch", "-j3"], "$ git fetch -j3\n"),
        (&["-n", "bash", "-j2", "make -j3"], "$ bash -c 'make -j3'\n"),
    ] {
        let (status, out, err) = run(&root, &[&only[..], args].concat());
        assert_eq!((status, out.as_str()), (0, expected), "{args:?}: {err}");
    }

    let (status, _, err) = run(&root, &["-j2", "list"]);
    let expected = "error: `gitter list` does not use --jobs\n  tip: it is for git, exec, bash, script and meta sync\n";
    assert_eq!((status, err.as_str()), (2, expected));
    let (status, _, err) = run(&root, &["-j0", "pull"]);
    assert!(status == 2 && err.starts_with("error: invalid value '0' for '--jobs"), "{err}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn fail_fast_skips_the_repositories_after_a_failure() {
    let root = workspace("fail-fast");
    let code = "touch ran; [ {_name_} != web ]";
    let ran = |repo: &str| {
        let file = root.join(repo).join("ran");
        file.exists() && fs::remove_file(file).is_ok()
    };
    let quiet = ["-i", "never", "-c", "never"];
    let failed = "failed  ./apps/web  exit status 1\n";

    let all = run(&root, &[&quiet[..], &["bash", code]].concat());
    assert_eq!(all, (1, String::new(), format!("{failed}2 ok, 1 failed\n")));
    assert_eq!((ran("tool"), ran("apps/web"), ran("libs/api")), (true, true, true));

    for args in [&["--fail-fast", "bash", code][..], &["bash", "--fail-fast", code]] {
        let some = run(&root, &[&quiet[..], args].concat());
        assert_eq!(some, (1, String::new(), format!("{failed}1 ok, 1 skipped, 1 failed\n")));
        assert_eq!((ran("tool"), ran("apps/web"), ran("libs/api")), (true, true, false));
    }

    // The skipped ones are not shown either.
    let (_, out, err) = run(&root, &["--fail-fast", "exec", "gitter-no-such-program"]);
    assert_eq!(out, "./tool\n$ gitter-no-such-program\n");
    let expected =
        "\nfailed  ./tool  not started: No such file or directory\n2 skipped, 1 failed\n";
    assert_eq!(err, expected);

    // Without a failure, and in a dry run, it changes nothing.
    for args in [&["exec", "echo", "hi"][..], &["-n", "exec", "false"]] {
        assert_eq!(run(&root, &[&["--fail-fast"], args].concat()), run(&root, args));
    }
    // After the program, it belongs to the program.
    let (_, out, _) = run(&root, &[&quiet[..], &["exec", "echo", "--fail-fast"]].concat());
    assert_eq!(out, "--fail-fast\n".repeat(3));
    let (status, _, err) = run(&root, &["--fail-fast", "list"]);
    let expected = "error: `gitter list` does not use --fail-fast\n  tip: it is for git, exec, bash and script\n";
    assert_eq!((status, err.as_str()), (2, expected));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn fail_fast_lets_running_jobs_finish() {
    let root = workspace("fail-fast-jobs");
    // `tool` fails while `web` is running, and `api` waits for one of them.
    let code = "case {_name_} in \
        tool) for i in $(seq 100); do [ -e ../apps/web/on ] && exit 1; sleep 0.1; done;; \
        web) touch on; sleep 0.7; echo web is done;; \
        api) echo api ran;; esac";
    let quiet = ["-i", "never", "-c", "never", "bash"];
    let (status, out, err) = run(&root, &[&quiet[..], &["-j2", "--fail-fast", code]].concat());
    assert_eq!((status, out.as_str()), (1, "web is done\n"));
    assert_eq!(err, "failed  ./tool  exit status 1\n1 ok, 1 skipped, 1 failed\n");

    let (status, out, err) = run(&root, &[&quiet[..], &["-j2", code]].concat());
    assert_eq!((status, out.as_str()), (1, "web is done\napi ran\n"));
    assert_eq!(err, "failed  ./tool  exit status 1\n2 ok, 1 failed\n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn plain_prints_only_what_the_commands_print() {
    let root = workspace("plain");
    let never = ["-i", "never", "-c", "never"];
    let commands = [
        &["exec", "--", "echo", "hi"][..],
        &["bash", "--", "echo {_name_}; echo problem >&2"],
        &["git", "--", "rev-parse", "--is-bare-repository"],
        &["exec", "--", "false"],
    ];
    for command in commands {
        let expected = run(&root, &[&never[..], command].concat());
        let (name, rest) = command.split_first().unwrap();
        let after_name = [&[*name, "--plain"], rest].concat();
        assert_eq!(run(&root, &[&["--plain"], command].concat()), expected, "{command:?}");
        assert_eq!(run(&root, &after_name), expected, "{command:?}");
        let jobs = [&["--plain", "-j3"], command].concat();
        assert_eq!(run(&root, &jobs).1, expected.1, "{command:?}");
    }
    let hi = run(&root, &["--plain", "exec", "echo", "hi"]);
    assert_eq!(hi, (0, "hi\n".repeat(3), String::new()));
    // Failures are still reported, on stderr.
    let (status, out, err) = run(&root, &["--plain", "exec", "false"]);
    assert_eq!((status, out.as_str()), (1, ""));
    assert!(err.ends_with("3 failed\n"), "{err}");

    // The options for the separate lines win, wherever they are.
    for args in [
        &["--plain", "-c", "always", "exec", "echo", "hi"][..],
        &["-c", "always", "exec", "--plain", "echo", "hi"],
        &["--plain", "exec", "-c", "always", "echo", "hi"],
    ] {
        let (_, out, _) = run(&root, args);
        assert_eq!(out, ["$ echo hi\nhi\n"; 3].join("\n"), "{args:?}");
    }
    let info = ["--plain", "-i", "always", "exec", "echo", "hi"];
    assert_eq!(run(&root, &info).1, "./tool\nhi\n\n./apps/web\nhi\n\n./libs/api\nhi\n");

    // A dry run still shows the commands.
    let (_, out, _) = run(&root, &["--plain", "-n", "exec", "echo", "hi"]);
    assert_eq!(out, "$ echo hi\n".repeat(3));
    // After the program, it belongs to the program.
    let (_, out, _) = run(&root, &["--plain", "exec", "echo", "--plain"]);
    assert_eq!(out, "--plain\n".repeat(3));
    let (status, _, err) = run(&root, &["--plain", "list"]);
    let expected =
        "error: `gitter list` does not use --plain\n  tip: it is for git, exec, bash and script\n";
    assert_eq!((status, err.as_str()), (2, expected));
    fs::remove_dir_all(root).unwrap();
}

/// The parsed standard output, and the exit code. Standard error must be empty.
fn json(root: &Path, args: &[&str]) -> (serde_json::Value, i32) {
    let mut command = Command::cargo_bin("gitter").unwrap();
    let output = command.current_dir(root).args(args).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&output.stderr), "", "{args:?}");
    (serde_json::from_slice(&output.stdout).unwrap(), output.status.code().unwrap())
}

#[test]
fn json_has_the_result_of_each_repository() {
    use serde_json::json as value;
    let root = workspace("json");
    let code = "echo out {_name_}; echo err >&2; test {_name_} != api || exit 3; printf '\\377'";
    let result = |path: &str, status: i32, tail: &str| {
        let name = path.rsplit('/').next().unwrap();
        value!({
            "path": path,
            "command": format!("sh -c '{}'", code.replace("{_name_}", name).replace('\'', r"'\''")),
            "status": status,
            "error": null,
            "stdout": format!("out {name}\n{tail}"),
            "stderr": "err\n",
        })
    };
    let expected = value!([
        result("tool", 0, "\u{fffd}"),
        result("apps/web", 0, "\u{fffd}"),
        result("libs/api", 3, ""),
    ]);
    for args in [
        &["--json", "exec", "sh", "-c", code][..],
        &["exec", "--json", "sh", "-c", code],
        &["--json", "-j3", "exec", "sh", "-c", code],
        &["--json", "--plain", "exec", "sh", "-c", code],
    ] {
        assert_eq!(json(&root, args), (expected.clone(), 1), "{args:?}");
    }

    // Without a command, for git; and what is after the program belongs to it.
    let (list, status) = json(&root, &["--json", "symbolic-ref", "HEAD"]);
    assert_eq!((&list[2]["stdout"], status), (&"refs/heads/main\n".into(), 0));
    assert_eq!(run(&root, &["--plain", "-f", "name:api", "exec", "echo", "--json"]).1, "--json\n");
    let (list, _) = json(&root, &["-q", "--json", "bash", "echo out; echo err >&2"]);
    assert_eq!((&list[0]["stdout"], &list[0]["stderr"]), (&value!(null), &"err\n".into()));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn json_tells_why_there_is_no_status() {
    let root = workspace("json-errors");
    let errors = |args: &[&str]| {
        let (list, code) = json(&root, args);
        let list = list.as_array().unwrap().iter();
        assert!(list.clone().all(|entry| entry["status"].is_null() || entry["status"] == 1));
        (list.map(|entry| entry["error"].to_string()).collect::<Vec<_>>().join(" "), code)
    };
    let (error, code) = errors(&["--json", "-f", "name:api", "exec", "no-such-program"]);
    assert!(error.starts_with("\"not started: ") && code == 1, "{error}");
    let killed = errors(&["--json", "-f", "name:api", "exec", "sh", "-c", "kill -9 $$"]);
    assert_eq!(killed, ("\"signal 9 (SIGKILL)\"".into(), 1));
    let skipped = errors(&["--json", "--fail-fast", "exec", "false"]);
    assert_eq!(skipped, ("null \"skipped\" \"skipped\"".into(), 1));
    let planned = errors(&["--json", "--dry-run", "exec", "false"]);
    assert_eq!(planned, ("null null null".into(), 0));
    assert_eq!(json(&root, &["--json", "-f", "name:none", "status"]), (serde_json::json!([]), 0));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn json_goes_before_any_command_that_has_it() {
    let root = workspace("json-place");
    let ls = json(&root, &["--json", "ls"]);
    assert_eq!(ls.0.as_array().unwrap().len(), 3);
    assert_eq!(ls, json(&root, &["ls", "--json"]));
    fs::write(root.join(".gitter.meta.toml"), "version = 1\n").unwrap();
    for command in [&["meta"][..], &["meta", "status"], &["meta", "list"]] {
        let before = json(&root, &[&["--json"], command].concat());
        assert_eq!(before, json(&root, &[command, &["--json"]].concat()), "{command:?}");
    }

    for (args, error) in [
        (&["--json", "ls", "--tree"][..], "`gitter list --tree` does not use --json"),
        (&["--json", "ls", "-t", "x"], "`gitter list --json` does not use --info-template"),
        (&["--json", "-a", "never", "status"], "`gitter --json` does not use --align"),
        (
            &["exec", "--json", "-i", "always", "true"],
            "`gitter exec --json` does not use --show-info",
        ),
        (&["--json", "meta", "init"], "`gitter meta init` does not use --json"),
        (&["--json", "help"], "`gitter help` does not use --json"),
    ] {
        let output = Command::cargo_bin("gitter")
            .unwrap()
            .current_dir(&root)
            .args(args)
            .output()
            .unwrap();
        let shown = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(shown.starts_with(&format!("error: {error}\n")), "{args:?} {shown}");
        assert_eq!((output.status.code(), output.stdout.len()), (Some(2), 0), "{args:?}");
    }
    // Defaults from variables are for other commands.
    let mut command = Command::cargo_bin("gitter").unwrap();
    command
        .current_dir(&root)
        .env("GITTER_ALIGN", "never")
        .args(["--json", "version"]);
    assert!(command.output().unwrap().status.success());
    fs::remove_dir_all(root).unwrap();
}
