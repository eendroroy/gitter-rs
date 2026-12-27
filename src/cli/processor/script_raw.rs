use crate::cli::gitter::{OutputArgs, RepoArgs, ScriptArgs, resolve_shell, shell_bin};
use crate::cli::processor::helper::{command, command_line, find_repos, find_script, run_per_repo};
use crate::repository::needed::Needed;

pub async fn script_raw(repo: &RepoArgs, cmd: &OutputArgs, scripting: &ScriptArgs) {
    let script = find_script(&scripting.path);
    let repos = find_repos(repo, Needed::NONE).await;

    let bin = shell_bin(resolve_shell(scripting.shell));

    run_per_repo(repo, cmd, &repos, |status| {
        let shown = command_line(bin, &[script.to_string_lossy()]);
        let command = command(bin, [script.as_os_str()], &status.repo_path);

        (shown, command)
    });
}
