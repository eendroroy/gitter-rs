use crate::cli::gitter::RepoArgs;
use crate::directory::find_repo_dirs::{find_repo_dirs, open_directory};
use crate::placeholder::processor::{needed_for, unknown_placeholders};
use crate::print_warn;
use crate::repository::filter_repositories::parse_filter;
use crate::repository::needed::Needed;
use crate::repository::repositories::Repositories;
use crate::repository::sort::sort_template;
use crate::style::tip;
use anstream::eprintln;
use std::path::Path;

/// `extra` lists the properties the caller needs beyond the sort template, and beyond the info
/// template if `info` says that its line is shown. Some of them take time, such as `{_dirty_}`.
pub async fn find_repos(repo: &RepoArgs, info: bool, extra: Needed) -> Repositories {
    let sort = sort_template(&repo.sort);
    let base_path = open_directory(&repo.directory);
    let repositories = find_repo_dirs(&base_path, repo.max_depth);
    let filter = repo.filter.as_deref().map(parse_filter);
    let display = needed_for(sort)
        | extra
        | if info { needed_for(&repo.info_template) } else { Needed::NONE };
    warn_unknown_placeholders("--sort", &repo.sort);

    let mut repos = Repositories::new(repositories, &base_path, filter.as_ref(), display).await;

    repos.sort(sort, repo.reverse);
    repos.compute_lengths();
    repos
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

/// Says why there is nothing to show or to run in, which would otherwise look like success.
pub fn note_if_none(repo: &RepoArgs, repos: &Repositories) {
    if !repos.props.is_empty() {
        return;
    }
    if repos.total > 0 {
        eprintln!("No repositories match the filter ({} found).", repos.total);
        return;
    }
    let place = if repo.directory == Path::new(".") {
        "the current directory".to_string()
    } else {
        repo.directory.display().to_string()
    };
    eprintln!("No repositories found in {place} (--max-depth {}).", repo.max_depth);
}
