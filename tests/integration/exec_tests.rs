#[test]
fn exec_runs_echo_with_repository_placeholders() {
    gitter_test!(
        args:  {"exec", "-d", "3", "-i", "never", "-c", "never", "-f", "path:.local+", "echo", "{_name_} {_commit:c_}"}
        stdout: {
            "repo_00 1",
            "repo_02 1",
            "repo_03 1",
            "repo_04 1",
            "repo_05 1",
            "repo_06 1",
            "repo_07 0",
            "repo_bare_00 1",
            "repo_bare_06 1",
            "repo_11 1",
        }
        stderr: {}
    );
}

#[test]
fn exec_displays_commands_and_their_output() {
    gitter_test!(
        args:  {"exec", "-d", "3", "-i", "never", "-f", "path:.local+", "echo", "{_name_} {_commit:c_}"}
        stdout: {
            r"\$ echo 'repo_00 1'",
            "repo_00 1",
            "^$",
            r"\$ echo 'repo_02 1'",
            "repo_02 1",
            "^$",
            r"\$ echo 'repo_03 1'",
            "repo_03 1",
            "^$",
            r"\$ echo 'repo_04 1'",
            "repo_04 1",
            "^$",
            r"\$ echo 'repo_05 1'",
            "repo_05 1",
            "^$",
            r"\$ echo 'repo_06 1'",
            "repo_06 1",
            "^$",
            r"\$ echo 'repo_07 0'",
            "repo_07 0",
            "^$",
            r"\$ echo 'repo_bare_00 1'",
            "repo_bare_00 1",
            "^$",
            r"\$ echo 'repo_bare_06 1'",
            "repo_bare_06 1",
            "^$",
            r"\$ echo 'repo_11 1'",
            "repo_11 1",
        }
        stderr: {}
    );
}

#[test]
fn exec_quiet_mode_suppresses_child_output() {
    gitter_test!(
        args:  {"exec", "-d", "3", "-i", "never", "-q", "-f", "path:.local+", "echo", "{_name_} {_commit:c_}"}
        stdout: {
            r"\$ echo 'repo_00 1'",
            r"\$ echo 'repo_02 1'",
            r"\$ echo 'repo_03 1'",
            r"\$ echo 'repo_04 1'",
            r"\$ echo 'repo_05 1'",
            r"\$ echo 'repo_06 1'",
            r"\$ echo 'repo_07 0'",
            r"\$ echo 'repo_bare_00 1'",
            r"\$ echo 'repo_bare_06 1'",
            r"\$ echo 'repo_11 1'",
        }
        stderr: {}
    );
}

#[test]
fn exec_resolves_repository_path_placeholders() {
    gitter_test!(
        args: { "exec", "-d", "3", "-i", "never", "-c", "never", "-f", "path:.local+", "basename", "{_path:a_}{_name_}" }
        stdout: {
            "repo_00",
            "repo_02",
            "repo_03",
            "repo_04",
            "repo_05",
            "repo_06",
            "repo_07",
            "repo_bare_00",
            "repo_bare_06",
            "repo_11",
        }
        stderr: {}
    );
}

#[test]
fn exec_preserves_argument_boundaries_after_placeholder_rendering() {
    gitter_test!(
        args: { "exec", "-d", "3", "-i", "never", "-c", "never", "-f", "name:repo_00", "printf", "[%s]", "{_name_} {_commit:c_}" }
        stdout: {
            "\\[repo_00 1\\]"
        }
        stderr: {}
    );
}

#[test]
fn exec_missing_program_is_reported_without_panic() {
    gitter_test_partial!(
        args: {
            "exec",
            "-d",
            "3",
            "-i",
            "never",
            "-c",
            "never",
            "-f",
            "name:repo_00",
            "definitely-missing-gitter-cmd"
        }
        stdout: { }
        stderr: { "failed  ./.local/repo_00  not started: " }
    );
}

#[test]
fn exec_preserves_embedded_quotes_in_rendered_arguments() {
    gitter_test!(
        args: {
            "exec",
            "-d",
            "3",
            "-i",
            "never",
            "-c",
            "never",
            "-f",
            "name:repo_00",
            "printf",
            "%s",
            "repo={_name_} quoted:\"x y\""
        }
        stdout: {
            r#"repo=repo_00 quoted:"x y""#
        }
        stderr: {}
    );
}
