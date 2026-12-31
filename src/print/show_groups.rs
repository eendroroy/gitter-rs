use super::{Columns, Mark, Report, note_if_none, show_progress};
use crate::contract::{Run, Search, Show, State, View};
use crate::macros::cannot_print;
use crate::program::{Accepted, Finished, problem};
use crate::workspace::repositories::Repositories;
use crate::{STYLE, println, status_line};
use std::cmp::Reverse;

/// For `--group`: prints each different result once, as soon as it is the first of its kind. Which
/// repositories gave which result is a list at the end. Lines are only added, never changed, so this
/// is the same in a terminal and in a file.
pub struct ShowGroups<'a> {
    view: &'a View,
    repos: &'a Repositories,
    groups: Vec<Group>,
}

/// Repositories with the same result. They have the number of the group in `ShowGroups`, plus one.
struct Group {
    /// Why it is not 0, if the exit status is another one, or if there is none.
    status: Option<String>,
    /// Standard output and standard error. As bytes, since text could make different ones equal, and
    /// on their own, since the order in which they arrive can vary.
    printed: (Vec<u8>, Vec<u8>),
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

    fn path(&self, index: usize) -> String {
        STYLE.repo(&self.repos.props[index].shown_repo())
    }

    fn print_list(&self) {
        let mut numbered: Vec<_> = self.groups.iter().zip(1..).collect();
        numbered.sort_by_key(|(group, number)| (Reverse(group.members.len()), *number));
        if !numbered.is_empty() {
            println!();
        }
        for (Group { members, .. }, number) in numbered {
            let count = members.len();
            let word = if count == 1 { "repository" } else { "repositories" };
            let paths: Vec<_> = members.iter().map(|index| self.path(*index)).collect();
            println!("[{number}] {count} {word}: {}", paths.join(", "));
        }
    }
}

impl Show for ShowGroups<'_> {
    fn header(&mut self, _index: usize, _shown: &str) {}

    fn output(&mut self, index: usize, finished: Finished) {
        let status = problem(&finished.status, Accepted::default());
        let printed = finished.bytes();
        let same = |group: &&mut Group| group.status == status && group.printed == printed;
        if let Some(group) = self.groups.iter_mut().find(same) {
            group.members.push(index);
            return;
        }
        if !self.groups.is_empty() {
            println!();
        }
        let number = self.groups.len() + 1;
        let note = status.as_ref().map(|status| format!("  {status}")).unwrap_or_default();
        println!("[{number}] {}{note}", self.path(index));
        finished.print().unwrap_or_else(|e| cannot_print(&e));
        if !finished.ends_line() {
            println!();
        }
        self.groups.push(Group {
            status,
            printed,
            members: vec![index],
        });
    }

    fn waits(&mut self, ended: usize, index: usize) {
        show_progress(ended, self.repos.props.len(), &self.repos.props[index].shown_repo());
    }

    fn end(&mut self, runs: &[Run]) {
        status_line::clear();
        self.print_list();
        let unreadable = &self.repos.unreadable;
        let failed = runs.iter().filter(|run| matches!(run.state, State::Failed(_))).count();
        if failed == 0 && unreadable.is_empty() {
            return;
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
