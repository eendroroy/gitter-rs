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

/// Presses the Tab key in an interactive zsh, which needs a terminal.
#[test]
#[cfg(unix)]
fn completion_works_in_zsh() {
    use assert_cmd::prelude::*;
    use std::fs;
    if !crate::installed("zsh") {
        return;
    }
    let cases = [
        ("gitter ru", "gitter run"),
        ("gitter run --v", "gitter run --verbose"),
        ("gitter meta la", "gitter meta label"),
        ("gitter meta sync --no", "gitter meta sync --no-checkout"),
        ("gitter tidy --d", "gitter tidy --delete"),
        // Names from the configuration file are plain text.
        ("gitter run unp", "gitter run unpushed"),
        ("gitter -q run -n a", "gitter -q run -n a:b"),
        ("gitter run '$", "gitter run '$(touch bad)'"),
        // By its path, also without a `gitter` in the PATH that knows them.
        ("./gitter run unp", "./gitter run unpushed"),
        ("~/gitter run unp", "~/gitter run unpushed"),
        ("gitter -q ls --tr", "gitter -q ls --tree"),
        ("gitter ls --sort au", "gitter ls --sort author"),
        ("gitter help fil", "gitter help filters"),
        ("gitter --work", "gitter --worktrees"),
    ];
    let root = std::env::temp_dir().join(format!("gitter-zsh-{}", std::process::id()));
    fs::create_dir_all(root.join(".gitter")).unwrap();
    let config = "[commands.unpushed]\nabout = \"$(touch bad) `touch bad`\"\nrun = [\"git\", \"log\"]\n\
                  [commands.\"a:b\"]\nrun = [\"git\", \"log\"]\n\
                  [commands.\"$(touch bad)\"]\nrun = [\"git\", \"log\"]\n";
    fs::write(root.join(".gitter/config.toml"), config).unwrap();
    let program = std::process::Command::cargo_bin("gitter").unwrap();
    // The Tab key completes the line, notes the result, and clears the line for the next one. The
    // shell ends by itself if nothing happens for a while.
    let startup = r#"
        TMOUT=20
        path=("${GITTER:h}" $path)
        ln -s "$GITTER" "$HOME/gitter"
        autoload -Uz compinit && compinit -u -D
        eval "$("$GITTER" completion zsh)"
        note() {
            local typed=$BUFFER
            zle complete-word
            # Where free text is possible too, zsh only lists the option at first.
            [[ $BUFFER == $typed ]] && zle complete-word
            print -r -- "$BUFFER" >> "$ZDOTDIR/results"
            BUFFER=
        }
        zle -N note
        bindkey '^I' note
        : > "$ZDOTDIR/ready"
    "#;
    fs::write(root.join(".zshrc"), startup).unwrap();
    let lines: String = cases.iter().map(|(typed, _)| format!("{typed}\t")).collect();
    let code = r#"
        zmodload zsh/zpty
        zpty shell zsh -d -i
        while [[ ! -e $ZDOTDIR/ready ]] && zpty -t shell; do sleep 0.05; done
        zpty -w -n shell "$LINES_TO_TYPE"$'exit\n'
        while zpty -r shell output; do :; done
    "#;
    let output = std::process::Command::new("zsh")
        .args(["-f", "-c", code])
        .current_dir(&root)
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("HOME", &root)
        .env("ZDOTDIR", &root)
        .env("GITTER", program.get_program())
        .env("LINES_TO_TYPE", lines)
        .env("TERM", "xterm")
        .output()
        .unwrap();
    let results = fs::read_to_string(root.join("results")).unwrap_or_default();
    let expected: Vec<_> = cases.iter().map(|(_, completed)| *completed).collect();
    assert_eq!(results.lines().map(str::trim_end).collect::<Vec<_>>(), expected, "{output:?}");
    assert!(!root.join("bad").exists());
    fs::remove_dir_all(root).unwrap();
}
