use super::{
    Columns, Mark, Report, note_hidden, note_if_none, print_info_line, show_progress,
    warn_unknown_placeholders,
};
use crate::STYLE;
use crate::contract::{HowToRun, Run, Search, Show, State, View};
use crate::macros::cannot_print;
use crate::program::Finished;
use crate::workspace::repositories::Repositories;
use crate::{eprintln, println, status_line};

/// For people: a line about each repository and the command, then its output. Failures are listed at
/// the end.
pub struct ShowText<'a> {
    view: &'a View,
    how: &'a HowToRun,
    repos: &'a Repositories,
    /// Whether the last output has no line break at its end. Progress would erase that part of it.
    is_open: bool,
    /// Whether there is something above, from which the next repository is separated.
    has_printed: bool,
}

impl<'a> ShowText<'a> {
    pub fn new(
        search: &Search,
        view: &'a View,
        how: &'a HowToRun,
        repos: &'a Repositories,
    ) -> Self {
        note_if_none(search, repos);
        if view.shows_info {
            warn_unknown_placeholders("--info-template", &view.template);
        }
        ShowText {
            view,
            how,
            repos,
            is_open: false,
            has_printed: false,
        }
    }

    /// Whether an empty line comes between the repositories: only between outputs of commands, and
    /// not when stdout is to hold nothing else.
    fn separates(&self) -> bool {
        let (view, how) = (self.view, self.how);
        (view.shows_info || view.shows_command) && !how.quiet && !how.dry_run
    }
}

impl Show for ShowText<'_> {
    fn header(&mut self, index: usize, shown: &str) {
        if self.separates() && self.has_printed {
            println!();
        }
        self.has_printed = true;
        if self.view.shows_info {
            print_info_line(self.view, &self.repos.props[index], self.repos.lens);
        }
        if self.how.dry_run || self.view.shows_command {
            println!("$ {}", shown);
        }
    }

    fn output(&mut self, _index: usize, finished: Finished) {
        status_line::clear();
        self.is_open = !finished.ends_line();
        finished.print().unwrap_or_else(|e| cannot_print(&e));
    }

    fn waits(&mut self, ended: usize, index: usize) {
        if !self.is_open {
            show_progress(ended, self.repos.props.len(), &self.repos.props[index].shown_repo());
        }
    }

    fn end(&mut self, runs: &[Run]) {
        status_line::clear();
        let count = runs.len();
        if self.how.dry_run && count > 0 {
            let word = if count == 1 { "repository" } else { "repositories" };
            eprintln!("{count} {word} {}", STYLE.note.apply("(dry run, nothing run)"));
        }

        let hidden = runs.iter().filter(|run| run.is_hidden).count();
        if hidden > 0 && self.separates() && self.has_printed {
            eprintln!();
        }
        note_hidden(hidden);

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
        if self.separates() && self.has_printed && hidden == 0 {
            eprintln!();
        }
        let columns = Columns::new(self.view, failures.iter().map(|(path, _)| (path.as_str(), "")));
        let mut report = Report::new(self.view, columns, &[Mark::Failed], false).on_stderr();
        if !self.how.dry_run {
            report.count(Mark::Ok, runs.iter().filter(|run| run.succeeded()).count());
            report.count(Mark::Skip, skipped);
        }
        for (path, problem) in &failures {
            report.path(Mark::Failed, path, problem);
        }
        report.summary("");
    }
}
