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
            .ends_with("list git exec bash script run tidy meta completion man help")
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
        ("gitter meta sync --no-c", "gitter meta sync --no-checkout"),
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
    fs::write(root.join(".gitter/config.toml"), SAVED).unwrap();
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

/// Saved commands with names and texts that a shell must not run or split.
const SAVED: &str = r#"
[commands.unpushed]
about = "$(touch bad) `touch bad`"
run = ["git", "log"]
[commands."a:b"]
run = ["git", "log"]
[commands."$(touch bad)"]
run = ["git", "log"]
[commands."two words"]
run = ["git", "log"]
"#;

/// Runs `code` in a directory with saved commands, and compares what it prints for each line of
/// `cases` (what is typed, and what is offered). `code` reads the lines from the file `lines`, and
/// the completion script is the file `script`.
fn offers_saved_commands(shell: &str, args: &[&str], code: &str, cases: &[(&str, &str)]) {
    use assert_cmd::prelude::*;
    use std::process::Command;
    use std::{env, fs, iter};
    let bin = if shell == "powershell" { "pwsh" } else { shell };
    if !crate::installed(bin) {
        return;
    }
    let root = env::temp_dir().join(format!("gitter-saved-{shell}-{}", std::process::id()));
    fs::create_dir_all(root.join(".gitter")).unwrap();
    fs::write(root.join(".gitter/config.toml"), SAVED).unwrap();
    let lines: String = cases.iter().map(|(typed, _)| format!("{typed}\n")).collect();
    fs::write(root.join("lines"), lines).unwrap();
    let script = Command::cargo_bin("gitter").unwrap().args(["completion", shell]).output();
    let mut script = String::from_utf8(script.unwrap().stdout).unwrap();
    if shell == "elvish" {
        // The module `edit:` needs a terminal.
        script = script
            .replace("set edit:completion:arg-completer[gitter] =", "var complete =")
            .replace("edit:complex-candidate", "candidate");
        script =
            format!("use str\nfn candidate {{|text &display=''| put $text }}\n{script}\n{code}");
        fs::write(root.join("code.elv"), script).unwrap();
    } else {
        fs::write(root.join("script"), script).unwrap();
    }
    let program = Command::cargo_bin("gitter").unwrap();
    let folder = std::path::Path::new(program.get_program()).parent().unwrap().to_path_buf();
    let path = env::var_os("PATH").unwrap_or_default();
    let path = env::join_paths(iter::once(folder).chain(env::split_paths(&path))).unwrap();
    let mut command = Command::new(bin);
    command.args(args);
    if shell != "elvish" {
        command.arg(code);
    }
    let output = command
        .current_dir(&root)
        .env("PATH", path)
        .env("XDG_CONFIG_HOME", root.join("config"))
        .output()
        .unwrap();
    let offered = String::from_utf8_lossy(&output.stdout);
    let expected: Vec<_> = cases.iter().map(|(_, offered)| *offered).collect();
    assert_eq!(offered.lines().map(str::trim_end).collect::<Vec<_>>(), expected, "{output:?}");
    assert!(!root.join("bad").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn bash_offers_saved_commands() {
    // Bash also splits words at colons.
    let code = r#"
        eval "$(cat script)"
        while IFS= read -r line; do
            read -ra COMP_WORDS <<< "${line//:/ : }"
            [[ $line == *[\ :] ]] && COMP_WORDS+=("")
            COMP_LINE=$line COMP_POINT=${#line} COMP_CWORD=$((${#COMP_WORDS[@]} - 1))
            _gitter "${COMP_WORDS[0]}" "${COMP_WORDS[COMP_CWORD]}" "${COMP_WORDS[COMP_CWORD - 1]}" 2> /dev/null
            printf '%s|' "${COMPREPLY[@]}"; echo
        done < lines
    "#;
    let cases = [
        ("gitter run ", r"\$\(touch\ bad\)|a:b|two\ words|unpushed|"),
        ("gitter run unp", "unpushed|"),
        ("gitter -q run a:", "b|"),
        ("gitter run -j 3 u", "unpushed|"),
        ("gitter run -j ", "|"),
        ("gitter run --verb", "--verbose|"),
        ("gitter run a:b unp", "|"),
        ("gitter run -- unp", "|"),
    ];
    offers_saved_commands("bash", &["-c"], code, &cases);
}

#[test]
fn fish_offers_saved_commands() {
    let code = "
        source script
        while read -l line
            echo (complete -C $line | string replace -r '\\t.*' '' | string join '|')
        end < lines
    ";
    let cases = [
        ("gitter run ", "$(touch bad)|a:b|two words|unpushed"),
        ("gitter run unp", "unpushed"),
        ("gitter -q run a:", "a:b"),
        ("gitter run -j 3 u", "unpushed"),
        ("gitter run --verb", "--verbose"),
        ("gitter run a:b unp", ""),
        ("gitter run -- unp", ""),
    ];
    offers_saved_commands("fish", &["--no-config", "-c"], code, &cases);
}

#[test]
fn powershell_offers_saved_commands() {
    let code = "
        Get-Content -Raw script | Invoke-Expression
        foreach ($line in Get-Content lines) {
            $found = (TabExpansion2 $line $line.Length).CompletionMatches
            ($found | Where-Object ResultType -ne ParameterName).CompletionText -join '|'
        }
    ";
    let cases = [
        ("gitter run ", "'$(touch bad)'|a:b|'two words'|unpushed"),
        ("gitter run unp", "unpushed"),
        ("gitter run -v tw", "'two words'"),
    ];
    offers_saved_commands("powershell", &["-NoProfile", "-Command"], code, &cases);
}

#[test]
fn elvish_offers_saved_commands() {
    let code = "
        for line [(from-lines < lines)] {
            var offered = [($complete (str:split ' ' $line))]
            echo (str:join '|' $offered[..5])
        }
    ";
    let cases = [("gitter run ", "$(touch bad)|a:b|two words|unpushed|-j")];
    offers_saved_commands("elvish", &["-norc", "code.elv"], code, &cases);
}
