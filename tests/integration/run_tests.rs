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
    command.current_dir(root).args(["-t", "{_path:r_}{_name_}"]);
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
tool
$ echo 'in tool'
in tool

apps/web
$ echo 'in web'
in web

libs/api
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
    let out =
        format!("tool\n{}\napps/web\n{}\nlibs/api\n{}", show("tool"), show("web"), show("api"));
    let err = "
failed  apps/web  exit status 3
failed  libs/api  signal 9 (SIGKILL)
1 ok, 2 failed
";
    assert_eq!(run(&root, &["exec", "sh", "-c", code]), (1, out, err.into()));

    let program = "gitter-no-such-program";
    let (status, _, err) = run(&root, &["-f", "name:tool", "exec", program]);
    let expected = "\nfailed  tool  not started: No such file or directory\n1 failed\n";
    assert_eq!((status, err.as_str()), (1, expected));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn failed_repositories_line_up_unless_told_otherwise() {
    let root = workspace("align");
    let args = ["-i", "never", "-c", "never", "exec", "false"];
    let aligned = run(&root, &[&["-a", "always"], &args[..]].concat());
    let rows = "\
failed  tool      exit status 1
failed  apps/web  exit status 1
failed  libs/api  exit status 1
3 failed
";
    // Without info lines and commands, there is nothing to separate.
    assert_eq!(aligned, (1, String::new(), rows.into()));

    let plain = rows.replace("tool      ", "tool  ");
    assert_eq!(run(&root, &args), (1, String::new(), plain));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn output_without_a_final_newline_does_not_run_into_the_next_repository() {
    let root = workspace("newline");
    let (_, out, _) = run(&root, &["-c", "never", "exec", "printf", "hi"]);
    assert_eq!(out, "tool\nhi\napps/web\nhi\nlibs/api\nhi");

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
    let out = "tool\n$ echo hi\napps/web\n$ echo hi\nlibs/api\n$ echo hi\n";
    assert_eq!(run(&root, &["-q", "exec", "echo", "hi"]), (0, out.into(), String::new()));

    let total = "3 repositories (dry run, nothing run)\n";
    assert_eq!(run(&root, &["-n", "exec", "echo", "hi"]), (0, out.into(), total.into()));

    let one = "1 repository (dry run, nothing run)\n";
    let out = "tool\n$ git pull\n";
    assert_eq!(run(&root, &["-n", "-f", "name:tool", "pull"]), (0, out.into(), one.into()));

    let (_, _, err) = run(&root, &["-q", "exec", "false"]);
    assert!(err.starts_with("failed  tool  "), "{err}");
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
