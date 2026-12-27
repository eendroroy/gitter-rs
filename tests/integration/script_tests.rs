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
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_07\s+on detached\s+\[\s*\] by\s*$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_07\s+on detached\s+\[\] by\s*$",
            "^$",
            r"^\.local/repo_bare_00 bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_bare_00\s+bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_bare_06 bare on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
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
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",

            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",

            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",

            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",

            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",

            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",

            r"^\.local/repo_07\s+on detached\s+\[\s*\] by\s*$",
            r"^\$ bash .* # with placeholders filled in$",

            r"^\.local/repo_bare_00 bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",

            r"^\.local/repo_bare_06 bare on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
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
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ zsh .* # with placeholders filled in$",
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ zsh .* # with placeholders filled in$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ zsh .* # with placeholders filled in$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ zsh .* # with placeholders filled in$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ zsh .* # with placeholders filled in$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ zsh .* # with placeholders filled in$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_07\s+on detached\s+\[\s*\] by\s*$",
            r"^\$ zsh .* # with placeholders filled in$",
            r"^\.local/repo_07\s+on detached\s+\[\] by\s*$",
            "^$",
            r"^\.local/repo_bare_00 bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ zsh .* # with placeholders filled in$",
            r"^\.local/repo_bare_00\s+bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_bare_06 bare on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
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
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_07\s+on detached\s+\[\s*\] by\s*$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_07\s+on detached\s+\[\] by\s*$",
            "^$",
            r"^\.local/repo_bare_00 bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .* # with placeholders filled in$",
            r"^\.local/repo_bare_00\s+bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_bare_06 bare on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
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
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ fish .* # with placeholders filled in$",
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ fish .* # with placeholders filled in$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ fish .* # with placeholders filled in$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ fish .* # with placeholders filled in$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ fish .* # with placeholders filled in$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ fish .* # with placeholders filled in$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_07\s+on detached\s+\[\s*\] by\s*$",
            r"^\$ fish .* # with placeholders filled in$",
            r"^\.local/repo_07\s+on detached\s+\[\] by\s*$",
            "^$",
            r"^\.local/repo_bare_00 bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ fish .* # with placeholders filled in$",
            r"^\.local/repo_bare_00\s+bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_bare_06 bare on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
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
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ elvish .* # with placeholders filled in$",
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ elvish .* # with placeholders filled in$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ elvish .* # with placeholders filled in$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ elvish .* # with placeholders filled in$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ elvish .* # with placeholders filled in$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ elvish .* # with placeholders filled in$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_07\s+on detached\s+\[\s*\] by\s*$",
            r"^\$ elvish .* # with placeholders filled in$",
            r"^\.local/repo_07\s+on detached\s+\[\] by\s*$",
            "^$",
            r"^\.local/repo_bare_00 bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ elvish .* # with placeholders filled in$",
            r"^\.local/repo_bare_00\s+bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_bare_06 bare on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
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
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ pwsh .* # with placeholders filled in$",
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ pwsh .* # with placeholders filled in$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ pwsh .* # with placeholders filled in$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ pwsh .* # with placeholders filled in$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ pwsh .* # with placeholders filled in$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ pwsh .* # with placeholders filled in$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_07\s+on detached\s+\[\s*\] by\s*$",
            r"^\$ pwsh .* # with placeholders filled in$",
            r"^\.local/repo_07\s+on detached\s+\[\] by\s*$",
            "^$",
            r"^\.local/repo_bare_00 bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ pwsh .* # with placeholders filled in$",
            r"^\.local/repo_bare_00\s+bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_bare_06 bare on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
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
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ powershell .* # with placeholders filled in$",
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ powershell .* # with placeholders filled in$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ powershell .* # with placeholders filled in$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ powershell .* # with placeholders filled in$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ powershell .* # with placeholders filled in$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ powershell .* # with placeholders filled in$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_07\s+on detached\s+\[\s*\] by\s*$",
            r"^\$ powershell .* # with placeholders filled in$",
            r"^\.local/repo_07\s+on detached\s+\[\] by\s*$",
            "^$",
            r"^\.local/repo_bare_00 bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ powershell .* # with placeholders filled in$",
            r"^\.local/repo_bare_00\s+bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            "^$",
            r"^\.local/repo_bare_06 bare on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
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
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .*$",
            r"^\{_path:r_\}\{_name_\} \{_bare_\} on \{_branch:n_\} \[\{_hash:8_\}\] by \{_author:n_\} \{_time:r_\}",
            "^$",
            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .*$",
            r"^\{_path:r_\}\{_name_\} \{_bare_\} on \{_branch:n_\} \[\{_hash:8_\}\] by \{_author:n_\} \{_time:r_\}",
            "^$",
            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .*$",
            r"^\{_path:r_\}\{_name_\} \{_bare_\} on \{_branch:n_\} \[\{_hash:8_\}\] by \{_author:n_\} \{_time:r_\}",
            "^$",
            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .*$",
            r"^\{_path:r_\}\{_name_\} \{_bare_\} on \{_branch:n_\} \[\{_hash:8_\}\] by \{_author:n_\} \{_time:r_\}",
            "^$",
            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .*$",
            r"^\{_path:r_\}\{_name_\} \{_bare_\} on \{_branch:n_\} \[\{_hash:8_\}\] by \{_author:n_\} \{_time:r_\}",
            "^$",
            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .*$",
            r"^\{_path:r_\}\{_name_\} \{_bare_\} on \{_branch:n_\} \[\{_hash:8_\}\] by \{_author:n_\} \{_time:r_\}",
            "^$",
            r"^\.local/repo_07\s+on detached\s+\[\s*\] by\s*$",
            r"^\$ bash .*$",
            r"^\{_path:r_\}\{_name_\} \{_bare_\} on \{_branch:n_\} \[\{_hash:8_\}\] by \{_author:n_\} \{_time:r_\}",
            "^$",
            r"^\.local/repo_bare_00 bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .*$",
            r"^\{_path:r_\}\{_name_\} \{_bare_\} on \{_branch:n_\} \[\{_hash:8_\}\] by \{_author:n_\} \{_time:r_\}",
            "^$",
            r"^\.local/repo_bare_06 bare on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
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
            r"^\.local/repo_00\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .*$",

            r"^\.local/repo_02\s+on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .*$",

            r"^\.local/repo_03\s+on feature/feature-3\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .*$",

            r"^\.local/repo_04\s+on feature/feature-4\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .*$",

            r"^\.local/repo_05\s+on feature/feature-5\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .*$",

            r"^\.local/repo_06\s+on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .*$",

            r"^\.local/repo_07\s+on detached\s+\[\s*\] by\s*$",
            r"^\$ bash .*$",

            r"^\.local/repo_bare_00 bare on master\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .*$",

            r"^\.local/repo_bare_06 bare on detached\s+\[[0-9a-f]{8}\] by indrajit\s+\d+ (s|mi|h|d|mo|y)\s*$",
            r"^\$ bash .*$",
        }
        stderr: { }
    );
}
