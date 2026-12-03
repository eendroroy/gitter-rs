use crate::cli::gitter::{BoolChoice, OutputArgs, RepoArgs};
use crate::print_error;
use crate::repository::print_info::print_info_line;
use crate::repository::repositories::{Properties, Repositories};
use std::process::{Command, Stdio};

/// Shared execution loop for commands that run once per discovered repository.
pub fn run_per_repo<F>(repo: &RepoArgs, output: &OutputArgs, repos: &Repositories, mut build: F)
where
    F: FnMut(&Properties) -> (String, Command),
{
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

        if let Err(e) = command.status() {
            print_error!("Unable to execute command in {}: {}", repo_status.repo_path, e);
        }
    });
}
