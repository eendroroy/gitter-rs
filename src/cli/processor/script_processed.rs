use crate::cli::gitter::{OutputArgs, RepoArgs, ScriptArgs, resolve_shell, shell_bin};
use crate::cli::processor::helper::{command, command_line, find_repos, read_script, run_per_repo};
use crate::placeholder::processor::needed_for;
use crate::placeholder::shell::{quote_powershell, render_shell};
use crate::print_error;
use colored::Colorize;

fn shell_eval_args(bin: &str, script: &str) -> Vec<String> {
    match bin {
        "powershell" | "pwsh" => {
            vec!["-Command".to_string(), format!("Invoke-Expression {}", quote_powershell(script))]
        }
        "elvish" => vec!["-c".to_string(), format!("eval '{}'", script.replace("'", "''"))],
        "bash" | "zsh" | "fish" => vec!["-c".to_string(), script.to_string()],
        _ => vec!["-c".to_string(), script.to_string()],
    }
}

pub async fn script_processed(repo: &RepoArgs, cmd: &OutputArgs, scpt: &ScriptArgs) {
    let shell = resolve_shell(scpt.shell);
    let bin = shell_bin(shell);

    let (script_path, bytes) = read_script(&scpt.path);
    let Ok(original) = String::from_utf8(bytes) else {
        print_error!("script {} is not valid UTF-8", scpt.path.display());
        std::process::exit(1);
    };
    let repos = find_repos(repo, needed_for(&original)).await;

    run_per_repo(repo, cmd, &repos, |status| {
        let (code, env) = render_shell(&original, shell, status);
        let bin_args = shell_eval_args(bin, &code);

        let shown = format!(
            "{} {}",
            command_line(bin, &[script_path.to_string_lossy()]),
            "# with placeholders filled in".dimmed()
        );
        let mut command = command(bin, &bin_args, &status.repo_path);
        env.export(&mut command);

        (shown, command)
    });
}
