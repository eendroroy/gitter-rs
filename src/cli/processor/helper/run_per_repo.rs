use crate::cli::gitter::{BoolChoice, OutputArgs, RepoArgs};
use crate::cli::processor::helper::{note_if_none, warn_unknown_placeholders};
use crate::print_error;
use crate::repository::print_info::print_info_line;
use crate::repository::repositories::{Properties, Repositories};
use anstream::println;
use std::process::{Command, Stdio};

/// Shared execution loop for commands that run once per discovered repository.
///
/// A failure does not stop the loop. Failures are listed at the end, and the process then exits
/// with status 1.
pub fn run_per_repo<F>(repo: &RepoArgs, output: &OutputArgs, repos: &Repositories, mut build: F)
where
    F: FnMut(&Properties) -> (String, Command),
{
    note_if_none(repo, repos);
    if output.show_info == BoolChoice::Always {
        warn_unknown_placeholders("--info-template", &repo.info_template);
    }

    let mut failures = Vec::new();

    repos.props.iter().for_each(|repo_status| {
        print_info_line(
            &repo.info_template,
            repo_status,
            Some(repos.lens),
            &repo.align,
            &output.show_info,
        );

        let (command_line, mut command) = build(repo_status);

        if output.dry_run || output.show_command == BoolChoice::Always {
            println!("$ {}", command_line);
        }

        if output.dry_run {
            return;
        }

        if output.quiet {
            command.stdout(Stdio::null());
        }

        let path = &repo_status.repo_path;
        match command.status() {
            Ok(status) if status.success() => {}
            Ok(status) => failures.push(format!("Command failed in {path}: {status}")),
            Err(e) => failures.push(format!("Unable to execute command in {path}: {e}")),
        }
    });

    if !failures.is_empty() {
        for failure in &failures {
            print_error!("{}", failure);
        }
        std::process::exit(1);
    }
}
