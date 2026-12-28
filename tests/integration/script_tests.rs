#[test]
fn script_execution_output() {
    gitter_test!(
        args: {
            "script",
            "--filter", "path:.local+",
            "--placeholder",
            "./scripts/script_test.sh",
        }
        stdout: {
            r"^\./\.local/repo_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_02\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_03\s+feature/feature-3\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_04\s+feature/feature-4\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_05\s+feature/feature-5\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_07\s+no commits\s+-\s+-\s+-$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_07\s+on detached\s+\[\] by\s*$",
            "^$",
            r"^\./\.local/repo_bare_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_bare_00\s+bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_bare_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_bare_06\s+bare on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$"
        }
        stderr: { }
    );
}

#[test]
fn script_execution_quiet() {
    gitter_test!(
        args: {
            "script",
            "--filter", "path:.local+",
            "--placeholder",
            "./scripts/script_test.sh",
            "--quiet",
        }
        stdout: {
            r"^\./\.local/repo_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .* # with placeholders filled in$",

            r"^\./\.local/repo_02\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .* # with placeholders filled in$",

            r"^\./\.local/repo_03\s+feature/feature-3\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .* # with placeholders filled in$",

            r"^\./\.local/repo_04\s+feature/feature-4\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .* # with placeholders filled in$",

            r"^\./\.local/repo_05\s+feature/feature-5\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .* # with placeholders filled in$",

            r"^\./\.local/repo_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .* # with placeholders filled in$",

            r"^\./\.local/repo_07\s+no commits\s+-\s+-\s+-$",
            r"^\$ bash .* # with placeholders filled in$",

            r"^\./\.local/repo_bare_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ bash .* # with placeholders filled in$",

            r"^\./\.local/repo_bare_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ bash .* # with placeholders filled in$",
        }
        stderr: { }
    );
}

#[test]
fn script_zsh_execution_output() {
    if !crate::installed("zsh") {
        return;
    }
    gitter_test!(
        args: {
            "script",
            "--filter", "path:.local+",
            "--placeholder",
            "./scripts/script_test.sh",
            "--shell", "zsh",
        }
        stdout: {
            r"^\./\.local/repo_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ zsh .* # with placeholders filled in$",
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_02\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ zsh .* # with placeholders filled in$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_03\s+feature/feature-3\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ zsh .* # with placeholders filled in$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_04\s+feature/feature-4\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ zsh .* # with placeholders filled in$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_05\s+feature/feature-5\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ zsh .* # with placeholders filled in$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ zsh .* # with placeholders filled in$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_07\s+no commits\s+-\s+-\s+-$",
            r"^\$ zsh .* # with placeholders filled in$",
            r"^\.local/repo_07\s+on detached\s+\[\] by\s*$",
            "^$",
            r"^\./\.local/repo_bare_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ zsh .* # with placeholders filled in$",
            r"^\.local/repo_bare_00\s+bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_bare_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ zsh .* # with placeholders filled in$",
            r"^\.local/repo_bare_06\s+bare on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$"
        }
        stderr: { }
    );
}

#[test]
fn script_bash_execution_output() {
    gitter_test!(
        args: {
            "script",
            "--filter", "path:.local+",
            "--placeholder",
            "./scripts/script_test.sh",
            "--shell", "bash",
        }
        stdout: {
            r"^\./\.local/repo_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_02\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_03\s+feature/feature-3\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_04\s+feature/feature-4\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_05\s+feature/feature-5\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_07\s+no commits\s+-\s+-\s+-$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_07\s+on detached\s+\[\] by\s*$",
            "^$",
            r"^\./\.local/repo_bare_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_bare_00\s+bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_bare_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_bare_06\s+bare on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$"
        }
        stderr: { }
    );
}

#[test]
fn script_fish_execution_output() {
    if !crate::installed("fish") {
        return;
    }
    gitter_test!(
        args: {
            "script",
            "--filter", "path:.local+",
            "--placeholder",
            "./scripts/script_test.sh",
            "--shell", "fish"
        }
        stdout: {
            r"^\./\.local/repo_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ fish .* # with placeholders filled in$",
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_02\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ fish .* # with placeholders filled in$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_03\s+feature/feature-3\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ fish .* # with placeholders filled in$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_04\s+feature/feature-4\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ fish .* # with placeholders filled in$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_05\s+feature/feature-5\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ fish .* # with placeholders filled in$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ fish .* # with placeholders filled in$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_07\s+no commits\s+-\s+-\s+-$",
            r"^\$ fish .* # with placeholders filled in$",
            r"^\.local/repo_07\s+on detached\s+\[\] by\s*$",
            "^$",
            r"^\./\.local/repo_bare_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ fish .* # with placeholders filled in$",
            r"^\.local/repo_bare_00\s+bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_bare_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ fish .* # with placeholders filled in$",
            r"^\.local/repo_bare_06\s+bare on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$"
        }
        stderr: { }
    );
}

#[test]
fn script_elvish_execution_output() {
    if !crate::installed("elvish") {
        return;
    }
    gitter_test!(
        args: {
            "script",
            "--filter", "path:.local+",
            "--placeholder",
            "./scripts/script_test.sh",
            "--shell", "elvish",
        }
        stdout: {
            r"^\./\.local/repo_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ elvish .* # with placeholders filled in$",
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_02\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ elvish .* # with placeholders filled in$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_03\s+feature/feature-3\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ elvish .* # with placeholders filled in$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_04\s+feature/feature-4\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ elvish .* # with placeholders filled in$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_05\s+feature/feature-5\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ elvish .* # with placeholders filled in$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ elvish .* # with placeholders filled in$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_07\s+no commits\s+-\s+-\s+-$",
            r"^\$ elvish .* # with placeholders filled in$",
            r"^\.local/repo_07\s+on detached\s+\[\] by\s*$",
            "^$",
            r"^\./\.local/repo_bare_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ elvish .* # with placeholders filled in$",
            r"^\.local/repo_bare_00\s+bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_bare_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ elvish .* # with placeholders filled in$",
            r"^\.local/repo_bare_06\s+bare on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$"
        }
        stderr: { }
    );
}

#[cfg(not(windows))]
#[test]
fn script_pwsh_execution_output() {
    if !crate::installed("pwsh") {
        return;
    }
    gitter_test!(
        args: {
            "script",
            "--filter", "path:.local+",
            "--placeholder",
            "./scripts/script_test.sh",
            "--shell", "powershell"
        }
        stdout: {
            r"^\./\.local/repo_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ pwsh .* # with placeholders filled in$",
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_02\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ pwsh .* # with placeholders filled in$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_03\s+feature/feature-3\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ pwsh .* # with placeholders filled in$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_04\s+feature/feature-4\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ pwsh .* # with placeholders filled in$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_05\s+feature/feature-5\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ pwsh .* # with placeholders filled in$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ pwsh .* # with placeholders filled in$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_07\s+no commits\s+-\s+-\s+-$",
            r"^\$ pwsh .* # with placeholders filled in$",
            r"^\.local/repo_07\s+on detached\s+\[\] by\s*$",
            "^$",
            r"^\./\.local/repo_bare_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ pwsh .* # with placeholders filled in$",
            r"^\.local/repo_bare_00\s+bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_bare_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ pwsh .* # with placeholders filled in$",
            r"^\.local/repo_bare_06\s+bare on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$"
        }
        stderr: { }
    );
}

#[cfg(windows)]
#[test]
fn script_powershell_execution_output() {
    gitter_test!(
        args: {
            "script",
            "--filter", "path:.local+",
            "--placeholder",
            "./scripts/script_test.sh",
            "--shell", "powershell"
        }
        stdout: {
            r"^\./\.local/repo_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ powershell .* # with placeholders filled in$",
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_02\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ powershell .* # with placeholders filled in$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_03\s+feature/feature-3\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ powershell .* # with placeholders filled in$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_04\s+feature/feature-4\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ powershell .* # with placeholders filled in$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_05\s+feature/feature-5\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ powershell .* # with placeholders filled in$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ powershell .* # with placeholders filled in$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_07\s+no commits\s+-\s+-\s+-$",
            r"^\$ powershell .* # with placeholders filled in$",
            r"^\.local/repo_07\s+on detached\s+\[\] by\s*$",
            "^$",
            r"^\./\.local/repo_bare_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ powershell .* # with placeholders filled in$",
            r"^\.local/repo_bare_00\s+bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\./\.local/repo_bare_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ powershell .* # with placeholders filled in$",
            r"^\.local/repo_bare_06\s+bare on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$"
        }
        stderr: { }
    );
}

#[test]
fn script_execution_output_without_placeholders() {
    gitter_test!(
        args: {
            "script",
            "--filter", "path:.local+",
            "./scripts/script_test.sh",
        }
        stdout: {
            r"^\./\.local/repo_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .*$",
            r"^\{_path:r_\}\{_name_\} \{_bare_\} on \{_branch:n_\} \[\{_hash:8_\}\] by \{_author:n_\} \{_time:r_\}",
            "^$",
            r"^\./\.local/repo_02\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .*$",
            r"^\{_path:r_\}\{_name_\} \{_bare_\} on \{_branch:n_\} \[\{_hash:8_\}\] by \{_author:n_\} \{_time:r_\}",
            "^$",
            r"^\./\.local/repo_03\s+feature/feature-3\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .*$",
            r"^\{_path:r_\}\{_name_\} \{_bare_\} on \{_branch:n_\} \[\{_hash:8_\}\] by \{_author:n_\} \{_time:r_\}",
            "^$",
            r"^\./\.local/repo_04\s+feature/feature-4\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .*$",
            r"^\{_path:r_\}\{_name_\} \{_bare_\} on \{_branch:n_\} \[\{_hash:8_\}\] by \{_author:n_\} \{_time:r_\}",
            "^$",
            r"^\./\.local/repo_05\s+feature/feature-5\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .*$",
            r"^\{_path:r_\}\{_name_\} \{_bare_\} on \{_branch:n_\} \[\{_hash:8_\}\] by \{_author:n_\} \{_time:r_\}",
            "^$",
            r"^\./\.local/repo_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .*$",
            r"^\{_path:r_\}\{_name_\} \{_bare_\} on \{_branch:n_\} \[\{_hash:8_\}\] by \{_author:n_\} \{_time:r_\}",
            "^$",
            r"^\./\.local/repo_07\s+no commits\s+-\s+-\s+-$",
            r"^\$ bash .*$",
            r"^\{_path:r_\}\{_name_\} \{_bare_\} on \{_branch:n_\} \[\{_hash:8_\}\] by \{_author:n_\} \{_time:r_\}",
            "^$",
            r"^\./\.local/repo_bare_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ bash .*$",
            r"^\{_path:r_\}\{_name_\} \{_bare_\} on \{_branch:n_\} \[\{_hash:8_\}\] by \{_author:n_\} \{_time:r_\}",
            "^$",
            r"^\./\.local/repo_bare_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ bash .*$",
            r"^\{_path:r_\}\{_name_\} \{_bare_\} on \{_branch:n_\} \[\{_hash:8_\}\] by \{_author:n_\} \{_time:r_\}",
        }
        stderr: { }
    );
}

#[test]
fn script_execution_without_placeholders_quiet() {
    gitter_test!(
        args: {
            "script",
            "--filter", "path:.local+",
            "./scripts/script_test.sh",
            "--quiet",
        }
        stdout: {
            r"^\./\.local/repo_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .*$",

            r"^\./\.local/repo_02\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .*$",

            r"^\./\.local/repo_03\s+feature/feature-3\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .*$",

            r"^\./\.local/repo_04\s+feature/feature-4\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .*$",

            r"^\./\.local/repo_05\s+feature/feature-5\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .*$",

            r"^\./\.local/repo_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit$",
            r"^\$ bash .*$",

            r"^\./\.local/repo_07\s+no commits\s+-\s+-\s+-$",
            r"^\$ bash .*$",

            r"^\./\.local/repo_bare_00\s+master\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ bash .*$",

            r"^\./\.local/repo_bare_06\s+detached\s+[0-9a-f]{8}\s+\d+ (s|mi|h|d|mo|y)\s+indrajit\s+bare$",
            r"^\$ bash .*$",
        }
        stderr: { }
    );
}

#[cfg(unix)]
mod arguments {
    use assert_cmd::prelude::*;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    /// Would create a file if any shell ran it.
    const HOSTILE: &str = "'; touch ran; $(touch ran) `touch ran` \u{2019}; touch ran #";

    /// A workspace with the repository `repo`, whose commit has the message `HOSTILE`.
    fn workspace(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("gitter-script-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("repo")).unwrap();
        for args in [&["init", "-q"][..], &["commit", "-q", "--allow-empty", "-m", HOSTILE]] {
            let status = Command::new("git")
                .args(args)
                .current_dir(root.join("repo"))
                .envs(crate::GIT_TEST_ENV)
                .status()
                .unwrap();
            assert!(status.success());
        }
        root
    }

    fn gitter(root: &Path, args: &[&str]) -> (Option<i32>, String, String) {
        let output = Command::cargo_bin("gitter")
            .unwrap()
            .current_dir(root)
            .envs(crate::GIT_TEST_ENV)
            .args(["-i", "never"])
            .args(args)
            .output()
            .unwrap();
        (
            output.status.code(),
            String::from_utf8(output.stdout).unwrap(),
            String::from_utf8(output.stderr).unwrap(),
        )
    }

    #[test]
    fn script_arguments_arrive_unchanged_in_every_shell() {
        let root = workspace("arguments");
        let loops = "for a in \"$@\"; do echo \"[$a]\"; done\n";
        for (shell, bin, file, code) in [
            ("bash", "bash", "s.sh", loops),
            ("zsh", "zsh", "s.sh", loops),
            ("fish", "fish", "s.fish", "for a in $argv; echo \"[$a]\"; end\n"),
            ("elvish", "elvish", "s.elv", "for a $args { echo '['$a']' }\n"),
            ("powershell", "pwsh", "s.ps1", "foreach ($a in $args) { \"[$a]\" }\n"),
        ] {
            if !crate::installed(bin) {
                continue;
            }
            fs::write(root.join(file), code).unwrap();
            for placeholders in [&[][..], &["-P"]] {
                let before = [&["-c", "never", "script", file, "-S", shell], placeholders].concat();
                let args = ["--", "-q", "two words", "{_name_}", "{_commit:s_}", "*", "--", "-c"];
                let (status, out, err) = gitter(&root, &[&before[..], &args].concat());
                let expected = format!("[-q]\n[two words]\n[repo]\n[{HOSTILE}]\n[*]\n[--]\n[-c]\n");
                assert_eq!((status, out), (Some(0), expected), "{shell} {placeholders:?}: {err}");
                assert!(!root.join("repo/ran").exists(), "{shell} {placeholders:?}");

                // No arguments, or nothing after `--`.
                assert_eq!(gitter(&root, &before).1, "", "{shell} {placeholders:?}");
                let (status, out, _) = gitter(&root, &[&before[..], &["--"]].concat());
                assert_eq!((status, out.as_str()), (Some(0), ""), "{shell} {placeholders:?}");
            }
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn script_with_arguments_knows_its_name_and_keeps_its_status() {
        let root = workspace("status");
        fs::write(root.join("s.sh"), "echo \"${0##*/} $#\"; exit 3\n").unwrap();
        fs::write(root.join("s.ps1"), "param($first, $second)\n\"$second $first\"\nexit 3\n")
            .unwrap();
        for (shell, bin, file, expected) in [
            ("bash", "bash", "s.sh", "s.sh 2\n"),
            ("zsh", "zsh", "s.sh", "s.sh 2\n"),
            ("powershell", "pwsh", "s.ps1", "b a\n"),
        ] {
            if !crate::installed(bin) {
                continue;
            }
            for placeholders in [&[][..], &["-P"]] {
                let args = ["-c", "never", "script", file, "-S", shell];
                let args = [&args[..], placeholders, &["--", "a", "b"]].concat();
                let (status, out, err) = gitter(&root, &args);
                assert_eq!((status, out.as_str()), (Some(1), expected), "{args:?}: {err}");
                assert!(err.contains("exit status 3"), "{args:?}: {err}");
            }
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn script_arguments_are_shown_and_need_two_hyphens() {
        let root = workspace("shown");
        fs::write(root.join("s.sh"), "echo \"$1\" > made\n").unwrap();
        let (_, out, _) =
            gitter(&root, &["-n", "script", "s.sh", "-S", "bash", "--", "{_name_}", "it's"]);
        assert!(out.starts_with("$ bash /") && out.ends_with("/s.sh repo \"it's\"\n"), "{out}");
        let (_, out, _) =
            gitter(&root, &["script", "-n", "-P", "-S", "bash", "s.sh", "--", "{_name_}"]);
        assert!(out.ends_with("/s.sh repo # with placeholders filled in\n"), "{out}");
        assert!(!root.join("repo/made").exists());

        // Without `--`, an option would be ambiguous: it could be for `gitter` or for the script.
        let (status, _, err) = gitter(&root, &["script", "s.sh", "a"]);
        assert_eq!(status, Some(2));
        assert!(err.starts_with("error: unexpected argument 'a' found"), "{err}");
        assert!(err.contains("gitter script [OPTIONS] <PATH> [-- <ARGS>...]"), "{err}");
        fs::remove_dir_all(root).unwrap();
    }
}
