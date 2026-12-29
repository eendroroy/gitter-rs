use super::attached_values::expand_attached_values;
use super::command::command_without_config;
use super::saved::expand;
use super::unused::{merge_how, reject_unused};
use super::{Gitter, RepoArgs};
use crate::config::Saved;
use crate::placeholder::processor::unknown_placeholders;
use crate::repository::filter_repositories::check_filter;
use crate::repository::sort::check_sort;
use clap::FromArgMatches;
use clap::error::ErrorKind;
use std::ffi::OsString;

/// What would stop a saved command before it runs anything, or make its output look wrong.
pub fn check_saved(saved: &Saved) -> Vec<String> {
    match parse(saved) {
        Ok(Some(repo)) => check_values(&repo),
        Ok(None) => Vec::new(),
        Err(problem) => vec![problem],
    }
}

/// The common options of the command, or `None` if there is nothing more to check.
fn parse(saved: &Saved) -> Result<Option<RepoArgs>, String> {
    let mut args = expand(saved, Vec::new(), Vec::new())?;
    let parse = |args: &[OsString]| {
        command_without_config().try_get_matches_from(expand_attached_values(args.to_vec()))
    };
    let is_incomplete = |result: &Result<_, clap::Error>| matches!(result, Err(e) if e.kind() == ErrorKind::MissingRequiredArgument);
    let mut matches = parse(&args);
    // What is missing can follow when it is run: `gitter run test -- cargo test`. Any text does here,
    // and no command needs more than a label and a repository.
    let mut added = 0;
    while is_incomplete(&matches) && added < 2 {
        args.push("x".into());
        added += 1;
        matches = parse(&args);
    }
    let matches = match matches {
        Ok(matches) => matches,
        // Not a mistake in the file, but in what was added.
        Err(_) if added > 0 => return Ok(None),
        // Help, or the version.
        Err(e) if !e.use_stderr() => return Ok(None),
        Err(e) => return Err(first_line(&e)),
    };
    let path = reject_unused(&matches).map_err(|unused| unused.problem)?;
    let mut cli = Gitter::from_arg_matches(&matches).map_err(|e| first_line(&e))?;
    merge_how(&mut cli, &path).map_err(|unused| unused.problem)?;
    Ok(Some(cli.repo))
}

fn check_values(repo: &RepoArgs) -> Vec<String> {
    let filter = repo.filter.as_deref().and_then(|filter| check_filter(filter).err());
    let filter = filter.map(|problem| format!("invalid filter: {problem}"));
    let templates = [("info-template", &repo.info_template), ("sort", &repo.sort)];
    let templates = templates.into_iter().filter_map(|(name, value)| check_template(name, value));
    filter.into_iter().chain(templates).collect()
}

/// What is wrong with the value of `sort` or `info-template`.
pub fn check_template(name: &str, value: &str) -> Option<String> {
    if name == "sort"
        && let Err(problem) = check_sort(value)
    {
        return Some(format!("invalid sort order: {problem}"));
    }
    let unknown = unknown_placeholders(value);
    let word = if unknown.len() == 1 { "placeholder" } else { "placeholders" };
    (!unknown.is_empty()).then(|| format!("unknown {word} {} in `{name}`", unknown.join(", ")))
}

/// The problem in an error of clap, without the usage and tips below it.
pub fn first_line(error: &clap::Error) -> String {
    let message = error.to_string();
    let first = message.lines().next().unwrap_or_default();
    first.trim_start_matches("error: ").to_string()
}
