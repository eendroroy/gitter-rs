#[test]
fn bash_runs_echo_with_repository_placeholders() {
    gitter_test!(
        args:  {"bash", "-d", "3", "-i", "never", "-c", "never", "-f", "path:.local+", "echo  {_name_} {_commit:c_}"}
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
fn bash_displays_commands_and_their_output() {
    gitter_test!(
        args:  {"bash", "-d", "3", "-i", "never", "-f", "path:.local+", "echo {_name_} {_commit:c_}"}
        stdout: {
            r"\$ bash -c 'echo repo_00 1'",
            "repo_00 1",
            "^$",
            r"\$ bash -c 'echo repo_02 1'",
            "repo_02 1",
            "^$",
            r"\$ bash -c 'echo repo_03 1'",
            "repo_03 1",
            "^$",
            r"\$ bash -c 'echo repo_04 1'",
            "repo_04 1",
            "^$",
            r"\$ bash -c 'echo repo_05 1'",
            "repo_05 1",
            "^$",
            r"\$ bash -c 'echo repo_06 1'",
            "repo_06 1",
            "^$",
            r"\$ bash -c 'echo repo_07 0'",
            "repo_07 0",
            "^$",
            r"\$ bash -c 'echo repo_bare_00 1'",
            "repo_bare_00 1",
            "^$",
            r"\$ bash -c 'echo repo_bare_06 1'",
            "repo_bare_06 1",
            "^$",
            r"\$ bash -c 'echo repo_11 1'",
            "repo_11 1",
        }
        stderr: {}
    );
}

#[test]
fn bash_quiet_mode_suppresses_child_output() {
    gitter_test!(
        args:  {"bash", "-d", "3", "-i", "never", "-f", "path:.local+", "-q", "echo {_name_} {_commit:c_}"}
        stdout: {
            r"\$ bash -c 'echo repo_00 1'",
            r"\$ bash -c 'echo repo_02 1'",
            r"\$ bash -c 'echo repo_03 1'",
            r"\$ bash -c 'echo repo_04 1'",
            r"\$ bash -c 'echo repo_05 1'",
            r"\$ bash -c 'echo repo_06 1'",
            r"\$ bash -c 'echo repo_07 0'",
            r"\$ bash -c 'echo repo_bare_00 1'",
            r"\$ bash -c 'echo repo_bare_06 1'",
            r"\$ bash -c 'echo repo_11 1'",
        }
        stderr: {}
    );
}

#[test]
fn bash_resolves_repository_path_placeholders() {
    gitter_test!(
        args: { "bash", "-d", "3", "-i", "never", "-c", "never", "-f", "path:.local+", "basename {_path:a_}{_name_}" }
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
