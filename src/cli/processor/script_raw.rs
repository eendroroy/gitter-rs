use crate::cli::gitter::{OutputArgs, RepoArgs, ScriptArgs, resolve_shell, shell_bin};
use crate::cli::processor::helper::{command, find_repos, read_script, run_per_repo};
use crate::repository::needed::Needed;
use colored::Colorize;

pub async fn script_raw(repo: &RepoArgs, cmd: &OutputArgs, scripting: &ScriptArgs) {
    let (script, _) = read_script(&scripting.path);
    let repos = find_repos(repo, Needed::NONE).await;

    let bin = shell_bin(resolve_shell(scripting.shell));

    run_per_repo(repo, cmd, &repos, |status| {
        let command_line = format!("{} {}", &bin.green(), script.to_string_lossy().yellow());
        let command = command(bin, [script.as_os_str()], &status.repo_path);

        (command_line, command)
    });
}
