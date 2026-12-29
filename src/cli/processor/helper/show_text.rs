use super::run_parallel::Finished;
use super::run_per_repo::{Run, Show, State};
use super::{note_if_none, warn_unknown_placeholders};
use crate::STYLE;
use crate::cli::gitter::{BoolChoice, OutputArgs, RepoArgs};
use crate::cli::processor::print::print_info_line;
use crate::cli::processor::report::{Columns, Mark, Report};
use crate::macros::cannot_print;
use crate::repository::repositories::Repositories;
use crate::{eprintln, println};

/// For people: a line about each repository and the command, then its output. Failures are listed at
/// the end.
pub struct ShowText<'a> {
    repo: &'a RepoArgs,
    output: &'a OutputArgs,
    repos: &'a Repositories,
}

impl<'a> ShowText<'a> {
    pub fn new(repo: &'a RepoArgs, output: &'a OutputArgs, repos: &'a Repositories) -> Self {
        note_if_none(repo, repos);
        if output.shows_info() {
            warn_unknown_placeholders("--info-template", &repo.info_template);
        }
        ShowText { repo, output, repos }
    }

    /// Whether an empty line comes between the repositories: only between outputs of commands, and
    /// not when stdout is to hold nothing else.
    fn separates(&self) -> bool {
        let output = self.output;
        (output.shows_info() || output.shows_command()) && !output.quiet && !output.dry_run
    }
}

impl Show for ShowText<'_> {
    fn header(&mut self, index: usize, shown: &str) {
        if self.separates() && index > 0 {
            println!();
        }
        if self.output.shows_info() {
            print_info_line(
                &self.repo.info_template,
                &self.repos.props[index],
                Some(self.repos.lens),
                &self.repo.align,
                &BoolChoice::Always,
            );
        }
        if self.output.dry_run || self.output.shows_command() {
            println!("$ {}", shown);
        }
    }

    fn output(&mut self, _index: usize, finished: Finished) {
        finished.print().unwrap_or_else(|e| cannot_print(&e));
    }

    fn end(&mut self, runs: &[Run]) {
        let count = runs.len();
        if self.output.dry_run && count > 0 {
            let word = if count == 1 { "repository" } else { "repositories" };
            eprintln!("{count} {word} {}", STYLE.note.apply("(dry run, nothing run)"));
        }

        let failed = runs.iter().zip(&self.repos.props).filter_map(|(run, props)| {
            let State::Failed(problem) = &run.state else {
                return None;
            };
            Some((props.shown_repo(), problem))
        });
        let unreadable = self.repos.unreadable.iter();
        let unreadable = unreadable.map(|failure| (failure.props.shown_repo(), &failure.reason));
        let failures: Vec<_> = failed.chain(unreadable).collect();
        if failures.is_empty() {
            return;
        }

        let skipped = runs.iter().filter(|run| matches!(run.state, State::Skipped)).count();
        if self.separates() && skipped < count {
            eprintln!();
        }
        let columns = Columns::new(self.repo, failures.iter().map(|(path, _)| (path.as_str(), "")));
        let mut report = Report::new(self.repo, columns, &[Mark::Failed], false).on_stderr();
        if !self.output.dry_run {
            report.count(Mark::Ok, runs.iter().filter(|run| run.succeeded()).count());
            report.count(Mark::Skip, skipped);
        }
        for (path, problem) in &failures {
            report.path(Mark::Failed, path, problem);
        }
        report.summary("");
    }
}
