//! Which repositories the common options select, and in which order.

use crate::cli::command_line::RepoArgs;
use crate::contract::Stop;
use crate::style::{show_controls, tip};
use crate::workspace::filter::{Filter, check_filter};
use crate::workspace::sort::{check_sort, sort_names};

/// The filter of `--filter`, if there is one.
pub fn filter(repo: &RepoArgs) -> Result<Option<Filter>, Stop> {
    let Some(text) = repo.filter.as_deref() else {
        return Ok(None);
    };
    check_filter(text).map(Some).map_err(|problem| {
        // Falling back to "no filter" would run commands in every repository.
        let advice = if text.trim().is_empty() {
            "leave out --filter to select every repository"
        } else {
            "see `gitter help filters`"
        };
        Stop::refused(format!("invalid filter: {}{}", show_controls(&problem), tip(advice)))
    })
}

/// The template for the value of `--sort`, which may be one of the short names.
pub fn sort_order(repo: &RepoArgs) -> Result<&str, Stop> {
    check_sort(&repo.sort).map_err(|problem| {
        let names = sort_names().collect::<Vec<_>>().join(", ");
        let tip = tip(&format!("use a template such as `{{_name_}}`, or one of {names}"));
        Stop::refused(format!("invalid sort order: {}{tip}", show_controls(problem)))
    })
}
