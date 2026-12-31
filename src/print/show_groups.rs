use super::{Columns, Mark, Report, note_hidden, note_if_none, show_progress};
use crate::contract::{Run, Search, Show, State, View};
use crate::macros::cannot_print;
use crate::program::{Accepted, Finished, problem};
use crate::workspace::repositories::Repositories;
use crate::{STYLE, eprintln, println, status_line};
use std::cmp::Reverse;

/// For `--group`: prints each different result once, below the repositories that gave it. That is
/// only known at the end, so until then there is nothing but the progress.
pub struct ShowGroups<'a> {
    view: &'a View,
    repos: &'a Repositories,
    groups: Vec<Group>,
}

/// Repositories with the same result.
struct Group {
    /// Why it is not 0, if the exit status is another one, or if there is none.
    status: Option<String>,
    /// The first one. The others are not kept.
    result: Finished,
    /// By their position.
    members: Vec<usize>,
}

impl<'a> ShowGroups<'a> {
    pub fn new(search: &Search, view: &'a View, repos: &'a Repositories) -> Self {
        note_if_none(search, repos);
        ShowGroups {
            view,
            repos,
            groups: Vec::new(),
        }
    }

    fn print_group(&self, group: &Group) {
        let count = group.members.len();
        let word = if count == 1 { "repository" } else { "repositories" };
        let paths = group.members.iter().map(|index| self.repos.props[*index].shown_repo());
        let paths: Vec<_> = paths.map(|path| STYLE.repo(&path)).collect();
        let status = group.status.as_ref().map(|status| format!("  {status}"));
        println!("{count} {word}: {}{}", paths.join(", "), status.unwrap_or_default());
        group.result.print().unwrap_or_else(|e| cannot_print(&e));
        if !group.result.ends_line() {
            println!();
        }
    }
}

impl Show for ShowGroups<'_> {
    fn header(&mut self, _index: usize, _shown: &str) {}

    fn output(&mut self, index: usize, finished: Finished) {
        let status = problem(&finished.status, Accepted::default());
        let same =
            |group: &&mut Group| group.status == status && group.result.has_same_output(&finished);
        match self.groups.iter_mut().find(same) {
            Some(group) => group.members.push(index),
            None => self.groups.push(Group {
                status,
                result: finished,
                members: vec![index],
            }),
        }
    }

    fn waits(&mut self, ended: usize, index: usize) {
        show_progress(ended, self.repos.props.len(), &self.repos.props[index].shown_repo());
    }

    fn end(&mut self, runs: &[Run]) {
        status_line::clear();
        // Those of the same size stay in the order of their first repositories.
        self.groups.sort_by_key(|group| Reverse(group.members.len()));
        for (index, group) in self.groups.iter().enumerate() {
            if index > 0 {
                println!();
            }
            self.print_group(group);
        }

        let hidden = runs.iter().filter(|run| run.is_hidden).count();
        if hidden > 0 && !self.groups.is_empty() {
            eprintln!();
        }
        note_hidden(hidden);

        let unreadable = &self.repos.unreadable;
        let failed = runs.iter().filter(|run| matches!(run.state, State::Failed(_))).count();
        if failed == 0 && unreadable.is_empty() {
            return;
        }
        if !self.groups.is_empty() && hidden == 0 {
            eprintln!();
        }
        let paths = unreadable.iter().map(|failure| (failure.props.shown_repo(), ""));
        let columns = Columns::new(self.view, paths);
        let mut report = Report::new(self.view, columns, &[Mark::Failed], false).on_stderr();
        report.count(Mark::Ok, runs.iter().filter(|run| run.succeeded()).count());
        let skipped = runs.iter().filter(|run| matches!(run.state, State::Skipped)).count();
        report.count(Mark::Skip, skipped);
        report.count(Mark::Failed, failed);
        for failure in unreadable {
            report.path(Mark::Failed, &failure.props.shown_repo(), &failure.reason);
        }
        report.summary("");
    }
}
