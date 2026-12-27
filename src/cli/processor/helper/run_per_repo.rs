use crate::cli::gitter::{BoolChoice, OutputArgs, RepoArgs};
use crate::cli::processor::helper::{note_if_none, warn_unknown_placeholders};
use crate::cli::processor::report::{Columns, Mark, Report};
use crate::repository::print_info::print_info_line;
use crate::repository::repositories::{Properties, Repositories};
use crate::style::reason;
use anstream::{eprintln, println};
use colored::Colorize;
use std::process::{Command, Stdio};

/// Shared execution loop for commands that run once per discovered repository. `build` returns the
/// command as it is shown, and the one to run.
///
/// A failure does not stop the loop. Failures are listed at the end, and the process then exits
/// with status 1.
pub fn run_per_repo<F>(repo: &RepoArgs, output: &OutputArgs, repos: &Repositories, mut build: F)
where
    F: FnMut(&Properties) -> (String, Command),
{
    note_if_none(repo, repos);
    let show_info = output.show_info == BoolChoice::Always;
    let show_command = output.show_command == BoolChoice::Always;
    if show_info {
        warn_unknown_placeholders("--info-template", &repo.info_template);
    }

    // Only between outputs of commands, and not when stdout is to hold nothing else.
    let separate = (show_info || show_command) && !output.quiet && !output.dry_run;
    let mut failures = Vec::new();

    for (index, props) in repos.props.iter().enumerate() {
        if separate && index > 0 {
            println!();
        }
        print_info_line(
            &repo.info_template,
            props,
            Some(repos.lens),
            &repo.align,
            &output.show_info,
        );

        let (shown, mut command) = build(props);

        if output.dry_run || show_command {
            println!("$ {}", shown);
        }

        if output.dry_run {
            continue;
        }

        if output.quiet {
            command.stdout(Stdio::null());
        }

        let problem = match command.status() {
            Ok(status) if status.success() => continue,
            // `exit status: 1` or `signal: 9 (SIGKILL)`
            Ok(status) => status.to_string().replacen(": ", " ", 1),
            Err(e) => format!("not started: {}", reason(&e)),
        };
        failures.push((format!("{}{}", props.relative_path, props.name), problem));
    }

    let count = repos.props.len();
    if output.dry_run && count > 0 {
        let word = if count == 1 { "repository" } else { "repositories" };
        eprintln!("{count} {word} {}", "(dry run, nothing run)".dimmed());
    }

    if !failures.is_empty() {
        if separate {
            eprintln!();
        }
        let columns = Columns::new(repo, failures.iter().map(|(path, _)| (path.as_str(), "")));
        let mut report = Report::new(repo, columns, &[Mark::Failed], false).on_stderr();
        report.count(Mark::Ok, count - failures.len());
        for (path, problem) in &failures {
            report.path(Mark::Failed, path, problem);
        }
        report.summary("");
        std::process::exit(1);
    }
}
