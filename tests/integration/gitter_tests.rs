#[test]
fn list_rejects_a_nonexistent_working_directory() {
    gitter_test!(
        args: { "list", "-d", "3", "-C", "/non/existent/directory" }
        stdout: { }
        stderr: { "^error: cannot open directory /non/existent/directory: No such file or directory$" }
    );
}

#[test]
fn common_options_before_or_after_command() {
    use assert_cmd::prelude::*;
    use std::process::Command;

    let run = |args: &[&str]| {
        let out = Command::cargo_bin("gitter")
            .unwrap()
            .envs(crate::GIT_TEST_ENV)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{:?}: {}", args, String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).to_string()
    };

    let before = run(&["-C", ".local", "-d", "3", "-a", "never", "-f", "name:repo_00", "list"]);
    let after = run(&["list", "-C", ".local", "-d", "3", "-a", "never", "-f", "name:repo_00"]);
    let mixed = run(&["-d", "3", "ls", "-C", ".local", "-a", "never", "-f", "name:repo_00"]);
    assert!(before.contains("repo_00"));
    assert_eq!(before, after);
    assert_eq!(before, mixed);

    let git_before =
        run(&["-C", ".local", "-f", "name:repo_00", "-i", "never", "git", "log", "-1"]);
    let git_after = run(&["git", "-C", ".local", "-f", "name:repo_00", "-i", "never", "log", "-1"]);
    let implicit = run(&["-C", ".local", "-f", "name:repo_00", "-i", "never", "log", "-1"]);
    assert_eq!(git_before, git_after);
    assert_eq!(git_before, implicit);
}

#[test]
fn values_may_be_attached_to_short_options() {
    use assert_cmd::prelude::*;
    use std::process::Command;

    let run = |line: &str| {
        let out = Command::cargo_bin("gitter")
            .unwrap()
            .envs(crate::GIT_TEST_ENV)
            .args(line.split(' '))
            .output()
            .unwrap();
        assert!(out.status.success(), "{line}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).to_string()
    };

    let list = "-C .local -d 1 -f name:repo_00 -r ls";
    assert!(run(list).starts_with("./repo_00 "), "{}", run(list));
    for same in [
        "-C.local -d1 -fname:repo_00 -r ls",
        "-C=.local -d=1 -f=name:repo_00 -r ls",
        "-C.local -rd1 -fname:repo_00 ls",
        "--cwd .local -rfname:repo_00 -d1 ls",
        "ls -C.local -rd1 -fname:repo_00",
    ] {
        assert_eq!(run(same), run(list), "{same}");
    }

    let log = "-C .local -d 1 -f name:repo_00 -i never git log -n1";
    assert!(run(log).starts_with("$ git log -n1\n"), "{}", run(log));
    for same in [
        "-C.local -d1 -fname:repo_00 -inever log -n1",
        "git -C.local -d1 -fname:repo_00 -inever log -n1",
        "g -C.local -d1 -fname:repo_00 -inever -- log -n1",
    ] {
        assert_eq!(run(same), run(log), "{same}");
    }

    // The program and git get their own arguments as they were given.
    let own = "-C.local -d1 -fname:repo_00 -inever";
    let echo = run(&format!("{own} exec -cnever echo -d1 -fname:x -C.local"));
    assert_eq!(echo, "-d1 -fname:x -C.local\n");
    let version = run(&format!("{own} -n -- -cuser.name=x version"));
    assert_eq!(version, "$ git -cuser.name=x version\n");
    let unknown = run(&format!("{own} -n --no-pager -cuser.name=x log -d1"));
    assert_eq!(unknown, "$ git --no-pager -cuser.name=x log -d1\n");
}

#[test]
fn bare_common_options_without_command_is_an_error() {
    gitter_test_partial!(
        args: { "-C", "." }
        stdout: { }
        stderr: { "a command or git arguments are required" }
    );
}

#[test]
fn cwd_alias_matches_pwd_option() {
    use assert_cmd::prelude::*;
    use std::process::Command;

    let run = |args: &[&str]| {
        let out = Command::cargo_bin("gitter")
            .unwrap()
            .envs(crate::GIT_TEST_ENV)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{:?}: {}", args, String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).to_string()
    };

    let with_pwd = run(&["--pwd", ".local", "-f", "name:repo_00", "-i", "never", "list"]);
    let with_cwd = run(&["--cwd", ".local", "-f", "name:repo_00", "-i", "never", "list"]);

    assert_eq!(with_pwd, with_cwd);
}

#[test]
#[cfg(unix)]
fn stops_quietly_when_the_reader_of_its_output_is_gone() {
    use std::os::unix::process::ExitStatusExt;
    const SIGPIPE: i32 = 13;

    for args in [&["list"][..], &["help", "filters"], &["completion", "bash"], &["--help"]] {
        // As in `gitter list | head`, once `head` has exited.
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_gitter"))
            .args(args)
            .stdout(writer)
            .output()
            .unwrap();

        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(stderr, "", "{args:?}");
        assert_eq!(output.status.signal(), Some(SIGPIPE), "{args:?}");
    }
}
