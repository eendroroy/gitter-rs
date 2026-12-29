use super::run_parallel::run_parallel;
use super::run_per_repo::{problem, save_failed};
use crate::cli::gitter::{OutputArgs, RepoArgs};
use crate::println;
use crate::repository::properties::Properties;
use crate::repository::repositories::Repositories;
use anstream::adapter::strip_str;
use serde_json::{Value, json};
use std::process::{Command, Stdio};

/// `run_per_repo` with `--json`: the results are one array, and nothing else is printed. It has an
/// entry for each repository, also for those that `--fail-fast` skipped. Those that are `unreadable`
/// are at the end.
pub fn run_json(
    repo: &RepoArgs,
    output: &OutputArgs,
    repos: &Repositories,
    build: impl FnMut(&Properties) -> (String, Command),
) {
    let (shown, mut commands): (Vec<_>, Vec<_>) = repos.props.iter().map(build).unzip();
    let mut results: Vec<Value> = repos
        .props
        .iter()
        .zip(&shown)
        .map(|(props, shown)| {
            json!({
                "path": props.json_path(),
                "command": strip_str(shown).to_string(), // it is in color
                "status": null,
                "error": if output.dry_run { Value::Null } else { "skipped".into() },
                "stdout": null,
                "stderr": null,
            })
        })
        .collect();

    let mut succeeded = vec![false; results.len()];
    if !output.dry_run {
        commands.iter_mut().for_each(|command| {
            command.stdout(if output.quiet { Stdio::null() } else { Stdio::piped() });
        });
        let jobs = output.jobs.min(commands.len());
        run_parallel(commands, jobs, output.fail_fast, output.timeout, |index, finished| {
            let problem = problem(&finished.status);
            let code = finished.status.as_ref().ok().and_then(|status| status.code());
            let (stdout, stderr) = finished.texts();
            succeeded[index] = problem.is_none();
            let result = &mut results[index];
            result["status"] = code.into();
            // An exit status says enough by itself.
            result["error"] = problem.filter(|_| code.is_none()).into();
            if !output.quiet {
                result["stdout"] = stdout.into();
            }
            result["stderr"] = stderr.into();
        });
        save_failed(repo, repos, |index| succeeded[index]);
    }

    results.extend(repos.unreadable.iter().map(|failure| {
        json!({
            "path": failure.props.json_path(),
            "command": null, // its placeholders have no values
            "status": null,
            "error": failure.reason,
            "stdout": null,
            "stderr": null,
        })
    }));
    println!("{:#}", Value::from(results));
    let failed = !output.dry_run && succeeded.contains(&false);
    if failed || !repos.unreadable.is_empty() {
        std::process::exit(1);
    }
}
