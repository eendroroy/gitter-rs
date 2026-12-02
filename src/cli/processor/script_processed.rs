use crate::cli::gitter::{OutputArgs, RepoArgs, ScriptArgs, resolve_shell, shell_bin};
use crate::cli::processor::helper::{command, find_repos, run_per_repo};
use crate::placeholder::processor::needed_for;
use crate::placeholder::processor::render_placeholders;
use colored::Colorize;
use std::fs;
use std::path::absolute;

fn shell_eval_args(bin: &str, script: &str) -> Vec<String> {
    match bin {
        "powershell" | "pwsh" => {
            vec!["-Command".to_string(), format!("Invoke-Expression @'\n{}\n'@\n", script)]
        }
        "elvish" => vec!["-c".to_string(), format!("eval '{}'", script.replace("'", "''"))],
        "fish" => vec!["-c".to_string(), format!("printf '%s' '{}' | source", script)],
        "bash" | "zsh" => vec!["-c".to_string(), script.to_string()],
        _ => vec!["-c".to_string(), script.to_string()],
    }
}

pub async fn script_processed(repo: &RepoArgs, cmd: &OutputArgs, scpt: &ScriptArgs) {
    let bin = shell_bin(resolve_shell(scpt.shell));

    let script_path = absolute(&scpt.path).expect("Unable to find script");
    let original = fs::read_to_string(&script_path).expect("Unable to read script file contents");
    let repos = find_repos(repo, needed_for(&original)).await;

    run_per_repo(repo, cmd, &repos, |status| {
        let evaluated = render_placeholders(&original, status);
        let bin_args = shell_eval_args(bin, &evaluated);

        let command_line = format!(
            "{} {} # Modified In-Memory",
            &bin.green(),
            script_path.to_string_lossy().yellow()
        );
        let command = command(bin, &bin_args, &status.repo_path);

        (command_line, command)
    });
}
