use crate::cli::gitter::BoolChoice;
use crate::cli::gitter::sort_parser::SortParser;
use clap::{Args, ValueHint};
use std::path::PathBuf;

const TEMPLATE: &str = "{_repo_}  {_dirty_}  {_branch:n_}  {_hash:8_}  {_time:r_}  {_author:n_}";

// The first paragraph is the help for `-h`, and all of them are the one for `--help`.
#[derive(Args, Debug, Clone)]
pub struct RepoArgs {
    /// Directory in which to look for repositories
    #[arg(short = 'C', long = "pwd", alias = "cwd", default_value = ".", value_hint = ValueHint::DirPath, global = true)]
    pub directory: PathBuf,

    /// How many levels of directories to look in
    ///
    /// 1 finds repositories directly in the directory, 2 also those one level further down, and so
    /// on. The variable GITTER_MAX_DEPTH sets another default.
    #[arg(short = 'd', long = "max-depth", value_name = "N", default_value = "2", env = "GITTER_MAX_DEPTH", hide_env = true, value_hint = ValueHint::Other, global = true)]
    pub max_depth: usize,

    /// The line about each repository, with placeholders
    #[arg(
        short = 't',
        long,
        global = true,
        value_name = "TEMPLATE",
        value_hint = ValueHint::Other,
        env = "GITTER_INFO_TEMPLATE",
        hide_env = true,
        default_value = TEMPLATE,
        hide_default_value = true,
        long_help = format!(
            "The line about each repository, with placeholders\n\n\
             See `gitter help placeholders`. `\\s` is a space that is always kept. The variable \
             GITTER_INFO_TEMPLATE sets another default.\n\n[default: \"{TEMPLATE}\"]"
        )
    )]
    pub info_template: String,

    /// Only the repositories that match the expression
    ///
    /// For example `name:api+ && !dirty:`. See `gitter help filters`.
    #[arg(short, long, value_name = "EXPRESSION", value_hint = ValueHint::Other, global = true)]
    pub filter: Option<String>,

    /// Only the repositories in which the last command failed or was skipped
    ///
    /// It counts what git, exec, bash or script ran in the same directory. Works together with
    /// --filter.
    #[arg(long, global = true)]
    pub failed: bool,

    /// Also the linked worktrees of repositories, from `git worktree add`
    ///
    /// The line about each one then also names its main repository.
    #[arg(long, global = true)]
    pub worktrees: bool,

    /// Align the columns
    ///
    /// The variable GITTER_ALIGN sets another default.
    #[arg(
        short,
        long,
        value_name = "WHEN",
        default_value = "always",
        env = "GITTER_ALIGN",
        hide_env = true,
        global = true
    )]
    pub align: BoolChoice,

    /// Sort by a detail such as name, time or size
    ///
    /// One of path, name, branch, author, language, remote, time, size, commits, ahead, behind,
    /// unpushed and stash, or a template of placeholders. Numbers, sizes and times are sorted by
    /// value. The variable GITTER_SORT sets another default.
    #[arg(
        short,
        long,
        value_name = "ORDER",
        env = "GITTER_SORT",
        hide_env = true,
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

impl RepoArgs {
    /// Tells linked worktrees apart from other repositories, unless there is another template.
    pub fn name_main_repos(&mut self) {
        if self.worktrees && self.info_template == TEMPLATE {
            self.info_template += "  {_worktree_}";
        }
    }
}
