use crate::contract::Search;
use crate::eprintln;
use crate::placeholder::processor::unknown_placeholders;
use crate::print_warn;
use crate::style::{one_line, tip};
use crate::workspace::repositories::{Repositories, Unreadable};
use std::path::Path;

/// Nothing is done with a repository if it is not known whether the filter matches.
pub fn warn_undecided(path: &str, reason: &str) {
    print_warn!("{path} {reason}, so the filter cannot be checked");
}

/// `warn_undecided` for all repositories that the search could not decide on.
pub fn warn_all_undecided(repos: &Repositories) {
    for Unreadable { props, reason } in &repos.undecided {
        warn_undecided(&props.shown_repo(), reason);
    }
}

/// A filter for the age does not match if the age is not known.
pub fn warn_unknown_age(name: &str, reason: &str) {
    print_warn!("{} {reason}", one_line(name));
}

/// Only for templates. In a command, such text may be meant as it is.
pub fn warn_unknown_placeholders(option: &str, template: &str) {
    let unknown = unknown_placeholders(template);
    if !unknown.is_empty() {
        let word = if unknown.len() == 1 { "placeholder" } else { "placeholders" };
        let tip = tip("see `gitter help placeholders`");
        print_warn!("unknown {word} {} in {option}{tip}", unknown.join(", "));
    }
}

/// So that a repository that `--hide-empty` leaves out is never a surprise.
pub fn note_hidden(count: usize) {
    if count > 0 {
        let word = if count == 1 { "repository" } else { "repositories" };
        eprintln!("{count} {word} without output");
    }
}

/// Says why there is nothing to show or to run in, which would otherwise look like success.
pub fn note_if_none(search: &Search, repos: &Repositories) {
    if !repos.props.is_empty() || !repos.unreadable.is_empty() {
        return;
    }
    if search.failed && repos.total == 0 {
        eprintln!("None of the repositories in which a command failed was found.");
        return;
    }
    if repos.total > 0 {
        eprintln!("No repositories match the filter ({} found).", repos.total);
        return;
    }
    let place = if search.directory == Path::new(".") {
        "the current directory".to_string()
    } else {
        search.directory.display().to_string()
    };
    eprintln!("No repositories found in {place} (--max-depth {}).", search.max_depth);
}
