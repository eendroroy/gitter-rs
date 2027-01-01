//! What is printed around the commands that run in each repository.
#![cfg(unix)]

use crate::support::{Outcome, git, gitter_command, init, outcome, temp_dir, with_time_limit};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// A workspace with the repositories `apps/web`, `libs/api` and `tool`, all without commits.
fn workspace(name: &str) -> PathBuf {
    let root = temp_dir(&format!("run-{name}"));
    for repo in ["apps/web", "libs/api", "tool"] {
        init(&root.join(repo));
    }
    root
}

/// Exit code, stdout and stderr, with only the name of a repository in its info line.
fn run(root: &Path, args: &[&str]) -> Outcome {
    let mut command = gitter_command(root);
    command.args(["-t", "{_repo_}"]);
    if !args.contains(&"-a") {
        command.args(["-a", "never"]);
    }
    outcome(command.args(args))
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
        (&["exec", "bash", "-c", "echo \"it's {_name_}\" | tr a-z A-Z"], "IT'S TOOL\n".to_string()),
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
fn one_and_many(root: &Path, jobs: &str, args: &[&str]) -> [Outcome; 2] {
    [run(root, args), run(root, &[&["-j", jobs], args].concat())]
}

#[test]
fn jobs_run_at_the_same_time_but_print_in_order() {
    let root = workspace("jobs");
    // Each one waits for the others to have started, and the first ends last.
    let code = "touch $ROOT/{_name_}.on; for i in $(seq 600); do \
        set -- $(find $ROOT -maxdepth 1 -name '*.on'); [ $# = 3 ] && break; sleep 0.1; done; \
        [ {_name_} = tool ] && sleep 0.5; echo {_name_} saw $#";
    let code = code.replace("$ROOT", &format!("'{}'", root.display()));
    let args = ["-i", "never", "-c", "never", "-j3", "exec", "bash", "-c", &code];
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
    let (status, out, _) =
        run(&root, &["-i", "never", "-c", "never", "-j2", "exec", "bash", "-c", &code]);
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
        &["exec", "bash", "-c", mixed][..],
        &["-q", "exec", "bash", "-c", mixed],
        &["-i", "never", "-c", "never", "exec", "bash", "-c", mixed],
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
    let [one, many] = one_and_many(&root, "2", &["exec", "bash", "-c", long]);
    assert!(one == many && many.1.len() > 900_000 && many.2.len() == 900_000);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn jobs_keep_errors_next_to_the_output_they_belong_to() {
    let root = workspace("jobs-streams");
    let code = "echo 1 {_name_}; sleep 0.3; echo 2 {_name_} >&2; sleep 0.3; echo 3 {_name_}";
    let log = fs::File::create(root.join("log")).unwrap();
    let status = gitter_command(&root)
        .args(["-i", "never", "-c", "never", "-j3", "exec", "bash", "-c", code])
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
        let output = gitter_command(&root)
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
        (&["-n", "exec", "-j2", "bash", "-c", "make -j3"], "$ bash -c 'make -j3'\n"),
    ] {
        let (status, out, err) = run(&root, &[&only[..], args].concat());
        assert_eq!((status, out.as_str()), (0, expected), "{args:?}: {err}");
    }

    let (status, _, err) = run(&root, &["-j2", "list"]);
    let expected = "error: `gitter list` does not use --jobs\n  tip: it is for git, exec, script, meta sync and --fetch\n";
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

    let all = run(&root, &[&quiet[..], &["exec", "bash", "-c", code]].concat());
    assert_eq!(all, (1, String::new(), format!("{failed}2 ok, 1 failed\n")));
    assert_eq!((ran("tool"), ran("apps/web"), ran("libs/api")), (true, true, true));

    for args in [
        &["--fail-fast", "exec", "bash", "-c", code][..],
        &["exec", "--fail-fast", "bash", "-c", code],
    ] {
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
    let expected =
        "error: `gitter list` does not use --fail-fast\n  tip: it is for git, exec and script\n";
    assert_eq!((status, err.as_str()), (2, expected));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn fail_fast_lets_running_jobs_finish() {
    let root = workspace("fail-fast-jobs");
    // `tool` fails while `web` is running, and `api` waits for one of them.
    let code = "case {_name_} in \
        tool) until [ -e ../apps/web/on ]; do sleep 0.1; done; touch fails; exit 1;; \
        web) touch on; until [ -e ../../tool/fails ]; do sleep 0.1; done; sleep 1; echo web is done;; \
        api) echo api ran;; esac";
    let never = ["-i", "never", "-c", "never"];
    let bash = ["exec", "bash", "-c", code];
    let (status, out, err) = run(&root, &[&never[..], &["-j2", "--fail-fast"], &bash].concat());
    assert_eq!((status, out.as_str()), (1, "web is done\n"));
    assert_eq!(err, "failed  ./tool  exit status 1\n1 ok, 1 skipped, 1 failed\n");

    let (status, out, err) = run(&root, &[&never[..], &["-j2"], &bash].concat());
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
        &["exec", "--", "bash", "-c", "echo {_name_}; echo problem >&2"],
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
        "error: `gitter list` does not use --plain\n  tip: it is for git, exec and script\n";
    assert_eq!((status, err.as_str()), (2, expected));
    fs::remove_dir_all(root).unwrap();
}

/// The parsed standard output, and the exit code. Standard error must be empty.
fn json(root: &Path, args: &[&str]) -> (serde_json::Value, i32) {
    let output = gitter_command(root).args(args).output().unwrap();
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
    let (list, _) = json(&root, &["-q", "--json", "exec", "bash", "-c", "echo out; echo err >&2"]);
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
        let output = gitter_command(&root).args(args).output().unwrap();
        let shown = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(shown.starts_with(&format!("error: {error}\n")), "{args:?} {shown}");
        assert_eq!((output.status.code(), output.stdout.len()), (Some(2), 0), "{args:?}");
    }
    fs::remove_dir_all(root).unwrap();
}

/// Whether a process ends, without waiting for it forever. Signals take effect a little later.
fn ends(pid: &str) -> bool {
    (0..300).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(100));
        let alive = Command::new("kill").args(["-0", pid.trim()]).output().unwrap();
        !alive.status.success()
    })
}

#[test]
fn timeout_stops_only_what_takes_too_long() {
    let root = workspace("timeout");
    let quiet = ["-i", "never", "-c", "never", "--timeout"];
    // It started another program, which has to end too.
    let code = "echo {_name_}; [ {_name_} != web ] || { sleep 60 & echo $! > pid; wait; }";
    for more in [&["exec", "bash", "-c", code][..], &["-j3", "exec", "bash", "-c", code]] {
        with_time_limit(|limit| {
            let failed = format!("failed  ./apps/web  stopped after {limit}\n2 ok, 1 failed\n");
            let result = run(&root, &[&quiet[..], &[limit], more].concat());
            (result, (1, "tool\nweb\napi\n".into(), failed))
        });
        assert!(ends(&fs::read_to_string(root.join("apps/web/pid")).unwrap()));
    }
    // Nothing changes for commands that are in time.
    for args in [&["exec", "echo", "hi"][..], &["exec", "false"], &["exec", "no-such-program"]] {
        assert_eq!(run(&root, &[&["--timeout", "1mi"], args].concat()), run(&root, args));
    }
    with_time_limit(|limit| {
        let args = ["--json", "--timeout", limit, "-f", "name:web", "exec", "bash", "-c", code];
        let (_, out, _) = outcome(gitter_command(&root).args(args));
        let list: serde_json::Value = serde_json::from_str(&out).unwrap();
        let found = ["error", "status", "stdout"].map(|name| list[0][name].clone());
        (found, [format!("stopped after {limit}").into(), serde_json::Value::Null, "web\n".into()])
    });
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn timeout_stops_commands_that_resist() {
    let root = workspace("timeout-resist");
    // `web` never stops printing, but not as fast as `yes`, as `gitter` keeps all of it.
    let code = "case {_name_} in \
        tool) trap '' TERM; echo $$ > pid; while :; do sleep 0.1; done;; \
        web) while :; do echo y; done;; \
        api) trap 'echo cleaned up; exit 0' TERM; sleep 60 & wait;; esac";
    let pid = root.join("tool/pid");
    with_time_limit(|limit| {
        let _ = fs::remove_file(&pid);
        let args = ["-j3", "-i", "never", "-c", "never", "--timeout", limit];
        let start = std::time::Instant::now();
        let (status, out, err) = run(&root, &[&args[..], &["exec", "bash", "-c", code]].concat());
        // Before `sleep 60` ends by itself.
        let is_in_time = start.elapsed().as_secs() < 50;
        // On a busy computer, it may be stopped before it has come so far.
        let has_ended = fs::read_to_string(&pid).is_ok_and(|pid| ends(&pid));
        let rows = ["./tool", "./apps/web", "./libs/api"]
            .map(|path| format!("failed  {path}  stopped after {limit}\n"));
        (
            (status, out.ends_with("cleaned up\n"), has_ended, is_in_time, err),
            (1, true, true, true, rows.concat() + "3 failed\n"),
        )
    });
    fs::remove_dir_all(root).unwrap();
}

/// Ends `gitter` with `kill` once the command has written its process ID to `pid`, and checks that
/// the command ends too. The caller decides where errors go.
fn kill_ends_both(gitter: &mut Command, pid: &Path) {
    let mut gitter = gitter.stdout(Stdio::null()).spawn().unwrap();
    let command = (0..600).find_map(|_| {
        std::thread::sleep(std::time::Duration::from_millis(100));
        fs::read_to_string(pid).ok().filter(|pid| pid.ends_with('\n'))
    });
    let start = std::time::Instant::now();
    // Not INT: it is ignored in jobs that a script runs in the background, and so in this test.
    Command::new("kill").args(["-TERM", &gitter.id().to_string()]).status().unwrap();
    assert!(!gitter.wait().unwrap().success());
    assert!(ends(&command.expect("the command did not start")));
    // Before `sleep 60` ends by itself.
    assert!(start.elapsed().as_secs() < 50, "{:?}", start.elapsed());
    fs::remove_file(pid).unwrap();
}

#[test]
fn killing_gitter_also_ends_its_commands() {
    let root = workspace("kill");
    let pid = root.join("tool/pid");
    for options in [&[][..], &["-j2"], &["--json"], &["--timeout", "1mi"]] {
        let mut gitter = gitter_command(&root);
        gitter.args(options).args([
            "-f",
            "name:tool",
            "exec",
            "bash",
            "-c",
            "echo $$ > pid; exec sleep 60",
        ]);
        kill_ends_both(&mut gitter, &pid);
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn killing_gitter_also_ends_what_commands_have_started() {
    let root = workspace("kill-below");
    let pid = root.join("tool/pid");
    let code = "sleep 60 & echo $! > pid; wait; true";
    let resists = format!("trap '' TERM; {code}");
    for args in [
        &["exec", "bash", "-c", code][..],
        &["-j2", "exec", "bash", "-c", code],
        &["exec", "bash", "-c", &resists],
    ] {
        let mut gitter = gitter_command(&root);
        gitter.args(["-f", "name:tool"]).args(args);
        kill_ends_both(&mut gitter, &pid);
    }
    fs::remove_dir_all(root).unwrap();
}

/// In a sandbox that does not allow `ps`, `gitter` knows only the commands that it has started itself.
#[test]
#[cfg(target_os = "macos")]
fn killing_gitter_ends_its_commands_also_without_ps() {
    let sandbox = |rule: &str| {
        let mut command = Command::new("sandbox-exec");
        command.args(["-p", &format!("(version 1)(allow default){rule}")]);
        command
    };
    // There can be no sandbox in another one.
    if !sandbox("").arg("true").output().is_ok_and(|output| output.status.success()) {
        return;
    }
    let root = workspace("kill-without-ps");
    let pid = root.join("tool/pid");
    let errors = root.join("errors");
    let below = "sleep 60 & echo $! > pid; wait; true";
    for (options, code) in [
        (&["-q"][..], "echo $$ > pid; exec sleep 60"),
        (&["-j2"], "echo $$ > pid; exec sleep 60"),
        (&["-j2"], "trap '' TERM; echo $$ > pid; while :; do sleep 0.1; done"),
        // With a time limit, a command shares a process group with what it has started.
        (&["--timeout", "1mi"], below),
    ] {
        let inner = gitter_command(&root);
        let mut gitter = sandbox("(deny process-exec (literal \"/bin/ps\"))");
        gitter.arg(inner.get_program()).current_dir(&root);
        gitter.envs(inner.get_envs().filter_map(|(name, value)| Some((name, value?))));
        gitter.args(options).args(["-f", "name:tool", "exec", "bash", "-c", code]);
        gitter.stderr(fs::File::create(&errors).unwrap());
        kill_ends_both(&mut gitter, &pid);
        let expected = "warning: cannot find out which programs run, so some that commands have \
                        started may go on\n";
        assert_eq!(fs::read_to_string(&errors).unwrap(), expected, "{options:?} {code}");
    }
    fs::remove_dir_all(root).unwrap();
}

/// Sent only to `gitter`, as the terminal would send it to the command too.
#[test]
fn a_second_interrupt_ends_commands_at_once() {
    let root = workspace("interrupt");
    let pid = root.join("tool/pid");
    let mut gitter = gitter_command(&root);
    gitter.args(["-f", "name:tool", "exec", "bash", "-c", "sleep 60 & echo $! > pid; wait; true"]);
    // SAFETY: only changes what happens with a signal. It is ignored in jobs that a script runs in
    // the background, and so perhaps in this test.
    unsafe {
        gitter.pre_exec(|| {
            libc::signal(libc::SIGINT, libc::SIG_DFL);
            Ok(())
        });
    }
    let gitter = gitter.stdout(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap();
    let wait = |time| std::thread::sleep(std::time::Duration::from_millis(time));
    let command = (0..600).find_map(|_| {
        wait(100);
        fs::read_to_string(&pid).ok().filter(|pid| pid.ends_with('\n'))
    });
    let interrupt = || {
        Command::new("kill").args(["-INT", &gitter.id().to_string()]).status().unwrap();
    };
    interrupt();
    wait(2000);
    let start = std::time::Instant::now();
    interrupt();
    let output = gitter.wait_with_output().unwrap();
    assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
    assert_eq!(output.status.signal(), Some(libc::SIGINT));
    let note = "Waiting for 2 programs to end. Ctrl-C again stops them now.\n";
    assert_eq!(String::from_utf8_lossy(&output.stderr), note);
    assert!(ends(&command.expect("the command did not start")));
    fs::remove_dir_all(root).unwrap();
}

/// Such as an editor or a server. Only what is still needed by a command ends with `gitter`.
#[test]
fn a_program_left_in_the_background_goes_on() {
    let root = workspace("background");
    let code = "sleep 60 > /dev/null 2>&1 & echo $! > pid";
    assert_eq!(run(&root, &["-f", "name:tool", "exec", "bash", "-c", code]).0, 0);
    let pid = fs::read_to_string(root.join("tool/pid")).unwrap();
    let kill = |signal| Command::new("kill").args([signal, pid.trim()]).status().unwrap();
    assert!(kill("-0").success());
    kill("-KILL");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn killing_gitter_also_ends_git() {
    let root = workspace("kill-git");
    git(&root.join("tool"), &["remote", "add", "origin", "https://example.com/tool.git"]);
    let metafile = "version = 1\n[[repos]]\npath = 'new'\nurl = 'https://example.com/new.git'\n";
    fs::write(root.join(".gitter.meta.toml"), metafile).unwrap();
    // In place of the real one, which would need a slow server.
    let (bin, pid) = (root.join("bin"), root.join("pid"));
    fs::create_dir(&bin).unwrap();
    fs::write(bin.join("git"), "#!/bin/sh\necho $$ > \"$PID_FILE\"\nexec sleep 60\n").unwrap();
    fs::set_permissions(bin.join("git"), fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    for args in [&["ls", "--fetch"][..], &["meta", "sync"]] {
        let mut gitter = gitter_command(&root);
        gitter.args(args).env("PATH", &path).env("PID_FILE", &pid);
        kill_ends_both(&mut gitter, &pid);
    }
    fs::remove_dir_all(root).unwrap();
}

/// `gitter` as on a full disk: the file for its output has the largest size that is allowed.
fn on_full_disk(root: &Path, args: &[&str]) -> Command {
    let limit = "trap '' XFSZ; exec > out; head -c 102400 /dev/zero; ulimit -f 100; \
        [ -z \"$GITTER_TEST_BOTH\" ] || exec 2>&1; exec \"$@\"";
    let command = gitter_command(root);
    let gitter = command.get_program().to_owned();
    let mut shell = Command::new("bash");
    shell.args(["-c", limit, "bash"]).arg(gitter).args(args).current_dir(root);
    shell.envs(command.get_envs().filter_map(|(name, value)| Some((name, value?))));
    // For `cargo xtask cov`, which could not write its data either, and would say so.
    shell.env("LLVM_PROFILE_FILE", "/dev/null");
    shell
}

#[test]
fn output_that_cannot_be_written_is_an_error() {
    let root = workspace("full");
    let expected = "error: cannot print the output: File too large\n";
    for args in [
        &["exec", "echo", "x"][..],
        &["exec", "-n", "echo", "x"],
        &["exec", "-j2", "echo", "x"],
        &["exec", "-j2", "--plain", "echo", "x"],
        &["exec", "--timeout", "1mi", "--plain", "echo", "x"],
        &["exec", "--json", "echo", "x"],
        &["ls"],
        &["ls", "--long"],
        &["ls", "--tree"],
        &["ls", "--json"],
        &["help", "filters"],
        &["help", "placeholders"],
        &["completion", "bash"],
        &["run", "--check"],
        &["meta", "init", "-n"],
    ] {
        let (status, out, err) = outcome(&mut on_full_disk(&root, args));
        assert_eq!((status, out.as_str(), err.as_str()), (1, "", expected), "{args:?}");
    }
    let (status, _, err) = outcome(&mut on_full_disk(&root, &["man"]));
    let expected = "error: cannot print the man page: File too large\n";
    assert_eq!((status, err.as_str()), (1, expected));
    // Nothing to write.
    let quiet = on_full_disk(&root, &["exec", "-j2", "-q", "--plain", "echo", "x"]).output();
    assert!(quiet.unwrap().status.success());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn an_error_does_not_need_a_place_to_print_it() {
    let root = workspace("full-both");
    for (args, expected) in
        [(&["ls"][..], 1), (&["ls", "-f", "name:none"], 0), (&["-C", "no", "ls"], 1)]
    {
        let mut args = args.to_vec();
        args.insert(0, "--color=never");
        let status = on_full_disk(&root, &args).env("GITTER_TEST_BOTH", "1").status().unwrap();
        assert_eq!(status.code(), Some(expected), "{args:?}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn sync_leaves_no_half_of_a_clone_if_output_cannot_be_written() {
    let root = workspace("full-sync");
    let entry = |name| format!("[[repos]]\npath = \"{name}\"\nurl = \"ssh://{name}/x\"\n");
    let metafile = format!("version = 1\n{}{}", entry("fast"), entry("slow"));
    fs::write(root.join(".gitter.meta.toml"), metafile).unwrap();
    let pid = root.join("pid");
    // `fast` fails, and so has a row, once the clone of `slow` runs.
    let ssh = format!(
        "case \"$*\" in *fast*) until [ -s {pid} ]; do sleep 0.1; done; exit 1;; esac; \
         echo $PPID > {pid}; exec sleep 5",
        pid = pid.display()
    );
    fs::write(root.join("ssh"), ssh).unwrap();
    let mut sync = on_full_disk(&root, &["meta", "sync"]);
    sync.env("GIT_SSH_COMMAND", format!("sh {}", root.join("ssh").display()));
    sync.env("GIT_SSH_VARIANT", "ssh");
    let (status, _, err) = outcome(&mut sync);
    assert_eq!((status, err.as_str()), (1, "error: cannot print the output: File too large\n"));
    assert!(ends(&fs::read_to_string(&pid).unwrap()));
    assert!(!root.join("slow").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn commands_do_not_go_on_if_output_cannot_be_written() {
    let root = workspace("full-stop");
    // `tool` is the first, and prints only once `apps/web` runs.
    let pid = root.join("pid");
    let code = "case {_name_} in \
        tool) until [ -s ../pid ]; do sleep 0.1; done; echo x;; \
        web) echo $$ > ../../pid; exec sleep 60;; \
        esac";
    for more in [&[][..], &["--timeout", "50s"]] {
        let args = [&["-j3", "--plain"], more, &["exec", "bash", "-c", code]].concat();
        let start = std::time::Instant::now();
        let (status, _, err) = outcome(&mut on_full_disk(&root, &args));
        assert_eq!((status, err.as_str()), (1, "error: cannot print the output: File too large\n"));
        assert!(start.elapsed().as_secs() < 50, "{:?}", start.elapsed());
        assert!(ends(&fs::read_to_string(&pid).unwrap()), "{more:?}");
        fs::remove_file(&pid).unwrap();
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn timeout_needs_a_time() {
    let root = workspace("timeout-value");
    for wrong in ["30", "5m", "0s"] {
        let (status, out, err) = run(&root, &["--timeout", wrong, "status"]);
        assert_eq!((status, out.as_str()), (2, ""));
        assert!(err.contains("use a time such as 30s, 5mi or 1h30mi"), "{err}");
    }
    let (status, _, err) = run(&root, &["--timeout", "5s", "list"]);
    assert!(status == 2 && err.contains("`gitter list` does not use --timeout"), "{err}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn failed_runs_again_only_where_it_failed() {
    let root = workspace("failed");
    let state = root.join("state");
    fs::create_dir_all(root.join("ws")).unwrap();
    for repo in ["apps", "libs", "tool"] {
        fs::rename(root.join(repo), root.join("ws").join(repo)).unwrap();
    }
    let run_in = |ws: &str, args: &[&str]| {
        let mut command = gitter_command(&root.join(ws));
        command.env("XDG_STATE_HOME", &state);
        if !args.contains(&"ls") && !args.contains(&"meta") {
            command.arg("--plain");
        }
        outcome(command.args(args))
    };
    let run = |args: &[&str]| run_in("ws", args);
    let echo = ["--failed", "-n", "exec", "true", "{_name_}"];
    let planned = || run(&echo).1;
    let test = "echo {_name_}; test -e ok";

    // Not everywhere if nothing is known.
    let (status, out, err) = run(&["--failed", "exec", "echo", "x"]);
    assert_eq!((status, out.as_str()), (1, ""));
    assert!(err.starts_with("error: no failed command is known in "), "{err}");

    fs::write(root.join("ws/tool/ok"), "").unwrap();
    assert_eq!(run(&["exec", "bash", "-c", test]).0, 1);
    // A dry run and a list change nothing.
    assert_eq!(planned(), "$ true web\n$ true api\n");
    assert_eq!(run(&["ls", "--failed", "-t", "{_name_}"]).1, "web\napi\n");
    let (_, _, err) = run(&echo);
    assert!(err.starts_with("Only where a command failed on 20"), "{err}");

    // Repair one. The other one still counts if a filter leaves it out.
    fs::write(root.join("ws/apps/web/ok"), "").unwrap();
    let (status, out, _) = run(&["--failed", "-f", "name:web", "exec", "bash", "-c", test]);
    assert_eq!((status, out.as_str()), (0, "web\n"));
    assert_eq!(planned(), "$ true api\n");
    // Another workspace has its own.
    fs::create_dir_all(root.join("other")).unwrap();
    assert_eq!(run_in("other", &echo).0, 1);
    // Nothing was run, so nothing changes.
    assert_eq!(run(&["-f", "name:none", "exec", "true"]).0, 0);
    assert_eq!(planned(), "$ true api\n");
    // Without a failure, nothing is left.
    fs::write(root.join("ws/libs/api/ok"), "").unwrap();
    assert_eq!(run(&["--failed", "exec", "bash", "-c", test]).1, "api\n");
    assert_eq!(run(&echo).0, 1);
    assert_eq!(fs::read_dir(state.join("gitter/failed")).unwrap().count(), 0);

    // Skipped ones count too, also with JSON and several at once.
    for more in [&["--fail-fast"][..], &["--fail-fast", "--json"], &["--fail-fast", "--timeout=9s"]]
    {
        assert_eq!(run(&[more, &["exec", "bash", "-c", "test {_name_} = tool"]].concat()).0, 1);
        assert_eq!(planned(), "$ true web\n$ true api\n", "{more:?}");
    }
    let (_, out, _) = run(&["--failed", "--json", "exec", "false"]);
    let list: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(list.as_array().unwrap().len(), 2);
    // One that is gone is named, and forgotten with the next run.
    fs::remove_dir_all(root.join("ws/libs")).unwrap();
    let (_, out, err) = run(&echo);
    assert!(out == "$ true web\n" && err.contains("warning: ./libs/api was not found"), "{err}");
    assert_eq!(run(&["--failed", "exec", "true"]).0, 0);
    assert_eq!(run(&echo).0, 1);

    // Nothing was written into the workspace, and a place that cannot be written is a warning.
    assert_eq!(fs::read_dir(root.join("ws")).unwrap().count(), 2);
    fs::remove_dir_all(&state).unwrap();
    fs::write(&state, "").unwrap();
    let (status, _, err) = run(&["exec", "false"]);
    assert!(status == 1 && err.contains("warning: cannot save for --failed"), "{err}");
    assert!(run(&["--failed", "meta"]).2.contains("does not use --failed"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn failed_runs_nothing_if_it_cannot_read_where_it_failed() {
    let root = workspace("failed-damaged");
    let state = root.join("state");
    fs::create_dir_all(root.join("ws")).unwrap();
    fs::rename(root.join("apps"), root.join("ws/apps")).unwrap();
    let run = |args: &[&str]| {
        outcome(gitter_command(&root.join("ws")).env("XDG_STATE_HOME", &state).args(args))
    };
    assert_eq!(run(&["exec", "false"]).0, 1);
    let mut files = fs::read_dir(state.join("gitter/failed")).unwrap();
    let file = files.next().unwrap().unwrap().path();

    let expected = format!("error: cannot read {}: ", file.display());
    let check = || {
        for args in [&["--failed", "exec", "touch", "RAN"][..], &["ls", "--failed"]] {
            let (status, out, err) = run(args);
            assert_eq!((status, out.as_str()), (1, ""), "{err}");
            assert!(err.starts_with(&expected), "{err}");
        }
        assert!(!root.join("ws/apps/api/RAN").exists());
    };
    // Not the JSON that was written, or no file at all.
    fs::write(&file, "{\"repos\": ").unwrap();
    check();
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    check();
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn directory_names_need_not_be_valid_text() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let root = temp_dir("run-names");
    let odd = |name: &[u8]| OsStr::from_bytes(name).to_os_string();
    if fs::create_dir(root.join(odd(b"caf\xe9"))).is_err() {
        println!("skipped: this system has only names that are valid text"); // such as macOS
        return fs::remove_dir_all(root).unwrap();
    }
    init(&root.join(odd(b"caf\xe9")).join("api"));
    init(&root.join(odd(b"w\xe9b")));

    let (status, out, err) = run(&root, &["ls"]);
    assert_eq!((status, out.as_str(), err.as_str()), (0, "./w\u{fffd}b\n./caf\u{fffd}/api\n", ""));
    // Commands run in the real directories.
    let (status, out, err) =
        run(&root, &["--plain", "exec", "bash", "-c", "touch here; echo {_name_}"]);
    assert_eq!((status, out.as_str(), err.as_str()), (0, "w\u{fffd}b\napi\n", ""));
    assert!(root.join(odd(b"caf\xe9")).join("api/here").exists());
    assert!(root.join(odd(b"w\xe9b")).join("here").exists());

    let state = root.join("state");
    let run = |args: &[&str]| {
        outcome(gitter_command(&root).env("XDG_STATE_HOME", &state).args(["--plain"]).args(args))
    };
    assert_eq!(run(&["exec", "bash", "-c", "test {_name_} = api"]).0, 1);
    assert_eq!(run(&["--failed", "exec", "echo", "{_name_}"]).1, "w\u{fffd}b\n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn ok_status_names_what_else_counts_as_success() {
    let root = workspace("ok-status");
    // Status 0, 1 and 3, in this order.
    let code = "case {_name_} in tool) exit 0;; web) exit 1;; api) exit 3;; esac";
    let quiet = ["-i", "never", "-c", "never"];
    let bash = ["exec", "bash", "-c", code];
    let with = |more: &[&str]| run(&root, &[&quiet[..], more, &bash].concat());

    for more in [&[][..], &["-j3"], &["--timeout", "9s"]] {
        let (status, _, err) = with(&[&["--ok-status", "1"], more].concat());
        let expected = "failed  ./libs/api  exit status 3\n2 ok, 1 failed\n";
        assert_eq!((status, err.as_str()), (1, expected), "{more:?}");
        assert_eq!(with(&[&["--ok-status=1,3"], more].concat()), (0, String::new(), String::new()));
    }
    // Nothing failed, so there is nothing to run again.
    assert_eq!(run(&root, &["--failed", "status"]).0, 1);

    // It goes on after a status that is fine.
    for more in [&["--fail-fast"][..], &["--fail-fast", "-j2"]] {
        let (_, _, err) = with(&[&["--ok-status", "1"], more].concat());
        assert!(err.ends_with("2 ok, 1 failed\n"), "{more:?} {err}");
    }

    // After `exec` too, and the JSON keeps the real status.
    let json = ["--json", "exec", "--ok-status", "1,3", "bash", "-c", code];
    let (status, out, _) = outcome(gitter_command(&root).args(json));
    let results: serde_json::Value = serde_json::from_str(&out).unwrap();
    let statuses = [0, 1, 2].map(|index| results[index]["status"].as_i64());
    assert_eq!((status, statuses), (0, [Some(0), Some(1), Some(3)]));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn ok_status_never_hides_what_has_no_status() {
    let root = workspace("ok-status-none");
    let all = (0..=255).map(|n| n.to_string()).collect::<Vec<_>>().join(",");
    for command in [
        &["exec", "gitter-no-such-program"][..],
        &["exec", "bash", "-c", "kill -9 $$"],
        &["--timeout", "1s", "exec", "sleep", "30"],
    ] {
        let (status, _, err) = run(&root, &[&["--ok-status", &all, "-j3"], command].concat());
        assert!(status == 1 && err.ends_with("3 failed\n"), "{command:?} {err}");
    }
    for wrong in ["256", "-1", "x", "", "1,"] {
        let (status, out, _) =
            run(&root, &[&format!("--ok-status={wrong}"), "exec", "touch", "ran"]);
        assert_eq!((status, out.as_str()), (2, ""), "{wrong}");
    }
    assert!(!root.join("tool/ran").exists());
    let (status, _, err) = run(&root, &["--ok-status", "1", "list"]);
    assert!(status == 2 && err.contains("does not use --ok-status"), "{err}");
    fs::remove_dir_all(root).unwrap();
}
