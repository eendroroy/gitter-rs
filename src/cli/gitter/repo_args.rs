use crate::cli::gitter::BoolChoice;
use crate::cli::gitter::sort_parser::SortParser;
use clap::{Args, ValueHint};
use std::path::PathBuf;

#[derive(Args, Debug, Clone)]
pub struct RepoArgs {
    /// Directory in which to look for repositories
    #[arg(short = 'C', long = "pwd", alias = "cwd", default_value = ".", value_hint = ValueHint::DirPath, global = true)]
    pub directory: PathBuf,

    /// How deep to look: 1 finds repositories directly in the directory, 2 also those one level
    /// further down, and so on
    #[arg(short = 'd', long = "max-depth", value_name = "N", default_value = "2", env = "GITTER_MAX_DEPTH", hide_env_values = true, value_hint = ValueHint::Other, global = true)]
    pub max_depth: usize,

    /// The line about each repository, with placeholders (see `gitter help placeholders`). `\s` is
    /// a space that is always kept
    #[arg(
        short = 't',
        long,
        global = true,
        value_name = "TEMPLATE",
        value_hint = ValueHint::Other,
        env = "GITTER_INFO_TEMPLATE",
        hide_env_values = true,
        default_value = "{_repo_}  {_branch:n_}  {_hash:8_}  {_time:r_}  {_author:n_}  {_bare_}"
    )]
    pub info_template: String,

    /// Only the repositories that match the expression (see `gitter help filters`)
    #[arg(short, long, value_name = "EXPRESSION", value_hint = ValueHint::Other, global = true)]
    pub filter: Option<String>,

    /// Align the columns
    #[arg(
        short,
        long,
        value_name = "WHEN",
        default_value = "always",
        env = "GITTER_ALIGN",
        hide_env_values = true,
        global = true
    )]
    pub align: BoolChoice,

    /// Sort by path, name, branch, author, language, remote, time, size, commits, ahead, behind or
    /// stash, or by a template of placeholders. Numbers, sizes and times are sorted by value
    #[arg(
        short,
        long,
        value_name = "ORDER",
        env = "GITTER_SORT",
        hide_env_values = true,
        default_value = "path",
        value_parser = SortParser,
        hide_possible_values = true,
        global = true
    )]
    pub sort: String,

    /// Reverse the sort order
    #[arg(short, long, global = true)]
    pub reverse: bool,
}
