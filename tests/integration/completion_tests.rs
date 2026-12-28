#[test]
fn completion_generates_output_for_the_default_shell() {
    gitter_test_present!(
        args: { "completion" }
        stdout: true
        stderr: false
    );
}

#[test]
fn completions_alias_generates_output_for_the_default_shell() {
    gitter_test_present!(
        args: { "completions" }
        stdout: true
        stderr: false
    );
}

#[test]
fn completion_displays_command_help() {
    gitter_test_partial!(
        args: { "completion", "--help" }
        stdout: {
            "Generate shell completion",
            "Usage: gitter completion [SHELL]",
            "Arguments:",
            "[SHELL]",
            "Shell to generate completion for",
            "Options:",
            "-h, --help",
            "Print help"
        }
        stderr: { }
    );
}

#[test]
fn completion_bash() {
    gitter_test_partial!(
        args: {"completion", "bash"}
        stdout: { "_gitter() {" }
        stderr: { }
    );
}

#[test]
fn completion_zsh() {
    gitter_test_partial!(
        args: { "completion", "zsh" }
        stdout: { "#compdef gitter" }
        stderr: { }
    );
}

#[test]
fn completion_fish() {
    gitter_test_partial!(
        args: { "completion", "fish" }
        stdout: { "__fish_gitter_global_optspecs" }
        stderr: { }
    );
}

#[test]
fn completion_elvish() {
    gitter_test_partial!(
        args: { "completion", "elvish" }
        stdout: { "edit:completion:arg-completer[gitter]" }
        stderr: { }
    );
}

#[test]
fn completion_powershell() {
    gitter_test_partial!(
        args: {"completion", "powershell" }
        stdout: { "Register-ArgumentCompleter -Native -CommandName 'gitter'" }
        stderr: { }
    );
}

#[test]
fn completion_offers_sort_names() {
    use assert_cmd::prelude::*;
    let names =
        "path name branch author language remote time size commits ahead behind unpushed stash";
    for shell in ["bash", "zsh", "fish"] {
        let output = std::process::Command::cargo_bin("gitter")
            .unwrap()
            .args(["completion", shell])
            .output()
            .unwrap();
        let script = String::from_utf8(output.stdout).unwrap();
        let offered = match shell {
            "fish" => names.split(' ').all(|name| script.contains(&format!("{name}\\t''"))),
            _ => script.contains(names),
        };
        assert!(offered, "{shell}");
        if shell == "fish" {
            let topics = "-f -a \"placeholders gitterignore filters completions config list ";
            assert!(script.contains(topics), "{script}");
        }
    }
}

#[test]
fn completion_works_in_bash() {
    use assert_cmd::prelude::*;
    if !crate::installed("bash") {
        return;
    }
    let program = std::process::Command::cargo_bin("gitter").unwrap();
    let complete = |words: &str| {
        let code = format!(
            "eval \"$('{}' completion bash)\"; COMP_WORDS=({words} ''); COMP_CWORD=$((${{#COMP_WORDS[@]}} - 1)); \
             _gitter gitter '' \"${{COMP_WORDS[COMP_CWORD - 1]}}\" 2>/dev/null; echo \"${{COMPREPLY[*]}}\"",
            program.get_program().to_str().unwrap().replace('\\', "/")
        );
        let output = std::process::Command::new("bash").args(["-c", &code]).output().unwrap();
        String::from_utf8(output.stdout).unwrap().trim().to_string()
    };
    let names =
        "path name branch author language remote time size commits ahead behind unpushed stash";
    assert_eq!(complete("gitter ls -s"), names);
    assert_eq!(complete("gitter --sort"), names);
    assert_eq!(complete("gitter ls -a"), "always never");
    // No file names where they cannot be meant.
    assert_eq!(complete("gitter ls -f"), "");
    assert_eq!(complete("gitter ls -t"), "");
    assert!(
        complete("gitter help")
            .ends_with("list git exec bash script run tidy meta completion help")
    );
}
