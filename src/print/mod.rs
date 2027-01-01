//! What is printed: the details of a repository, rows with totals, notes, and the results of a command
//! in each repository.

mod details;
mod info;
mod json;
mod notes;
mod progress;
mod report;
mod show_groups;
mod show_json;
mod show_text;
mod tree;

pub use details::print_details;
pub use info::{needed_for_info, print_info_line};
pub use json::to_json;
pub use notes::{
    note_hidden, note_if_none, warn_all_undecided, warn_undecided, warn_unknown_age,
    warn_unknown_placeholders,
};
pub use progress::show_progress;
pub use report::{Columns, Mark, Report};
pub use tree::print_tree;

use crate::contract::{HowToRun, Search, Show, View};
use crate::workspace::repositories::Repositories;
use show_groups::ShowGroups;
use show_json::ShowJson;
use show_text::ShowText;

/// What prints the results of a command in each of the repositories that `search` found: as text,
/// as JSON, or each different result once.
pub fn show<'a>(
    search: &Search,
    view: &'a View,
    how: &'a HowToRun,
    repos: &'a Repositories,
) -> Box<dyn Show + 'a> {
    if view.json {
        Box::new(ShowJson::new(repos, how.dry_run, how.quiet))
    } else if view.groups {
        Box::new(ShowGroups::new(search, view, repos))
    } else {
        Box::new(ShowText::new(search, view, how, repos))
    }
}
