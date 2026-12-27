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
