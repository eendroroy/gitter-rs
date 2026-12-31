//! The details of one repository.

use crate::address::{web_page, without_password};
use crate::repository::helper::{
    Remote, Tags, Tracking, get_absolute_path, get_absolute_time, get_age, get_bare,
    get_branch_count, get_branch_name, get_changes, get_commit_count, get_commit_summary,
    get_contributor_count, get_current_branch, get_current_commit_info, get_default_branch,
    get_fetched, get_languages, get_local_branches, get_main_repo, get_relative_path,
    get_relative_time, get_release, get_remote_count, get_remotes, get_repo_name, get_repo_size,
    get_repo_state, get_shallow, get_stash_count, get_tag_count, get_tags, get_tracking,
    get_unpushed, get_user, get_worktree_count,
};
use crate::repository::needed::Needed;
use crate::repository::open::open;
use crate::repository::units::humanize_size;
use crate::style::one_line;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Clone)]
pub struct Properties {
    pub repo_path: PathBuf, // to use as repo working directory, not a placeholder
    pub absolute_path: String,
    pub relative_path: String,
    pub is_workspace: bool, // the working directory itself, which also has an empty relative path
    pub nesting: usize,
    pub repo_size: String,
    pub size_bytes: usize,
    pub remote_name: String,
    pub remote_fetch: String,
    pub remote_push: String,
    pub remote_web: String, // the page that belongs to `remote_fetch`, without a password
    pub remotes: Vec<Remote>, // all of them; the three fields above describe the first
    pub name: String,
    pub branch: String,
    // `branch` alone cannot tell these apart: a real branch may be named "detached".
    pub on_branch: bool,
    pub is_detached: bool,
    pub local_branches: Vec<String>, // only for filters
    /// The one of the remote, without the name of that. Empty if it is not known.
    pub default_branch: String,
    pub branch_count: usize,
    pub commit_hash: String,
    pub commit_count: usize,
    pub contributor_count: usize,
    pub author_name: String,
    pub author_email: String,
    pub relative_time: String,
    pub relative_time_combined: String,
    pub absolute_time: String,
    pub timestamp: Option<i64>, // seconds since 1970
    pub is_dirty: bool,
    pub changes: String, // so many files
    pub is_bare: bool,
    pub top_lang: String,
    pub languages: Vec<(String, usize)>, // with their lines of code, most first
    pub upstream: String,
    pub ahead: String,
    pub behind: String,
    pub fetched: Option<i64>, // seconds since 1970
    pub fetched_age: String,
    pub upstream_gone: String, // configured, but it does not exist
    pub unpushed: String,
    pub all_tags: Vec<String>,     // only for filters
    pub current_tags: Vec<String>, // those on the current commit, also only for filters
    /// The one of these that Git chooses, or `untagged`.
    pub tag: String,
    pub has_tag: bool,
    /// The nearest tag in the history, or `untagged`, which can be the name of a tag too.
    pub release: String,
    pub has_release: bool,
    pub unreleased: String,
    pub has_commits: bool, // only known with `tag` or `release`
    pub repo_state: String,
    pub is_shallow: bool,
    pub user_name: String,
    pub user_email: String,
    pub commit_summary: String,
    pub remote_count: usize,
    pub tag_count: usize,
    pub worktree_count: usize,
    pub stash_count: usize,
    pub labels: Vec<String>, // from the metafile
    /// For a linked worktree: the main repository, relative to the working directory if it is below.
    pub worktree_of: String,
    /// The name of that repository.
    pub main_name: String,
}

/// Stands for a value that a repository does not have, in info lines.
const MISSING: &str = "-";

/// Stands for a tag if there is none, as `detached` for the branch.
const UNTAGGED: &str = "untagged";

pub fn or_missing(value: &str) -> &str {
    if value.is_empty() { MISSING } else { value }
}

/// How output shows a path below the working directory, also one with control characters. Commands,
/// JSON and the metafile get it as it is, without the `./`.
pub fn shown_path(path: &str) -> String {
    format!("./{}", one_line(path))
}

impl Properties {
    /// Path and name, relative to the working directory.
    pub fn repo(&self) -> String {
        format!("{}{}", self.relative_path, self.name)
    }

    /// `repo` for programs: the working directory itself is `.`.
    pub fn json_path(&self) -> String {
        if self.is_workspace { ".".into() } else { self.repo() }
    }

    /// `repo` as people read it. Only the working directory itself has no `./` in front.
    pub fn shown_repo(&self) -> String {
        if self.is_workspace {
            one_line(&self.name)
        } else {
            shown_path(&self.repo())
        }
    }

    /// A copy for output and JSON. Only filters and the commands that run get the passwords in
    /// addresses.
    pub fn without_passwords(&self) -> Self {
        let mut copy = self.clone();
        for remote in &mut copy.remotes {
            for url in [&mut remote.fetch_url, &mut remote.push_url] {
                *url = without_password(url);
            }
        }
        for url in [&mut copy.remote_fetch, &mut copy.remote_push] {
            *url = without_password(url);
        }
        copy
    }

    /// A copy for output that people read. Names, messages and addresses come from others, and must
    /// not control the terminal. Commands, filters and JSON need the real ones. It has no passwords
    /// either.
    pub fn shown(&self) -> Self {
        let mut shown = self.without_passwords();
        shown.repo_path = one_line(&self.repo_path.to_string_lossy()).into();
        for remote in &mut shown.remotes {
            for text in [&mut remote.name, &mut remote.fetch_url, &mut remote.push_url] {
                *text = one_line(text);
            }
        }
        for text in [
            &mut shown.absolute_path,
            &mut shown.relative_path,
            &mut shown.name,
            &mut shown.remote_name,
            &mut shown.remote_fetch,
            &mut shown.remote_push,
            &mut shown.remote_web,
            &mut shown.branch,
            &mut shown.default_branch,
            &mut shown.tag,
            &mut shown.release,
            &mut shown.upstream,
            &mut shown.upstream_gone,
            &mut shown.author_name,
            &mut shown.author_email,
            &mut shown.user_name,
            &mut shown.user_email,
            &mut shown.commit_summary,
            &mut shown.worktree_of,
            &mut shown.main_name,
        ] {
            *text = one_line(text);
        }
        shown
    }

    /// Whether the working tree has a file or directory at `path`, also one that Git ignores.
    pub fn has_path(&self, path: &str) -> bool {
        // Not cloned yet, so `path` would be looked up in the current directory.
        let is_there = !self.repo_path.as_os_str().is_empty();
        is_there && !self.is_bare && self.repo_path.join(path).symlink_metadata().is_ok()
    }

    pub fn lines_of_code(&self) -> usize {
        self.languages.iter().map(|(_, lines)| lines).sum()
    }

    pub fn labels_text(&self) -> String {
        self.labels.join(",")
    }

    /// `worktree_of` as people read it.
    pub fn shown_main(&self) -> String {
        let is_path = Path::new(&self.worktree_of).is_absolute() || self.worktree_of == ".";
        if is_path {
            one_line(&self.worktree_of)
        } else {
            shown_path(&self.worktree_of)
        }
    }

    pub fn is_on_default(&self) -> bool {
        self.on_branch && self.branch == self.default_branch
    }

    /// The branch as info lines show it.
    pub fn branch_text(&self) -> &str {
        if self.on_branch || self.is_detached {
            &self.branch
        } else {
            "no commits"
        }
    }

    /// The tag as info lines show it. Without commits, there cannot be one.
    pub fn tag_text(&self) -> &str {
        if self.has_commits { &self.tag } else { MISSING }
    }

    /// The same for the release.
    pub fn release_text(&self) -> &str {
        if self.has_commits { &self.release } else { MISSING }
    }

    #[inline]
    pub fn dirty_marker(&self) -> &'static str {
        if self.is_dirty { "dirty" } else { "" }
    }

    #[inline]
    pub fn bare_marker(&self) -> &'static str {
        if self.is_bare { "bare" } else { "" }
    }

    #[inline]
    pub fn shallow_marker(&self) -> &'static str {
        if self.is_shallow { "shallow" } else { "" }
    }

    /// Opens the repository and computes the always-cheap fields plus those in `needed`.
    pub fn new(path: &Path, base_path: &Path, needed: Needed) -> Result<Self, String> {
        let mut repository = open(path)?;
        let mut props = Self {
            is_bare: get_bare(&repository),
            ..Self::unread(path, base_path)
        };
        if let Some(main) = get_main_repo(&repository) {
            let below = main.strip_prefix(base_path).unwrap_or(&main);
            props.worktree_of = match below.to_string_lossy() {
                path if path.is_empty() => ".".to_string(),
                path => path.into_owned(),
            };
            props.main_name = get_repo_name(&main);
        }
        props.fill(&mut repository, needed);
        Ok(props)
    }

    /// Only where the repository is, which is known without opening it.
    pub fn unread(path: &Path, base_path: &Path) -> Self {
        let (relative_path, nesting) = get_relative_path(path, base_path);
        Self {
            repo_path: path.to_path_buf(),
            absolute_path: get_absolute_path(path),
            relative_path,
            is_workspace: path == base_path,
            nesting,
            name: get_repo_name(path),
            ..Default::default()
        }
    }

    /// Computes additional fields on an already built `Properties`.
    pub fn extend(&mut self, needed: Needed) -> Result<(), String> {
        self.fill(&mut open(&self.repo_path)?, needed);
        Ok(())
    }

    fn fill(&mut self, repository: &mut git2::Repository, needed: Needed) {
        if needed.has(Needed::REMOTE) {
            self.remotes = get_remotes(repository);
            let first = self.remotes.first().cloned().unwrap_or_default();
            self.remote_web = web_page(&first.fetch_url).unwrap_or_default();
            (self.remote_name, self.remote_fetch, self.remote_push) =
                (first.name, first.fetch_url, first.push_url);
        }
        if needed.has(Needed::BRANCH) {
            self.on_branch = get_branch_name(repository).is_some();
            self.branch = get_current_branch(repository);
            self.is_detached = repository.head_detached().unwrap_or(false);
        }
        if needed.has(Needed::LOCAL_BRANCHES) {
            self.local_branches = get_local_branches(repository);
        }
        if needed.has(Needed::DEFAULT_BRANCH) {
            self.default_branch = get_default_branch(repository);
        }
        if needed.has(Needed::BRANCH_COUNT) {
            self.branch_count = get_branch_count(repository);
        }
        if needed.has(Needed::COMMIT_COUNT) {
            self.commit_count = get_commit_count(repository);
        }
        if needed.has(Needed::CONTRIBUTORS) {
            self.contributor_count = get_contributor_count(repository);
        }
        if needed.has(Needed::DIRTY) {
            let changes = get_changes(repository);
            self.is_dirty = changes.is_some_and(|count| count > 0);
            self.changes = changes.map(|count| count.to_string()).unwrap_or_default();
        }
        if needed.has(Needed::SIZE) {
            self.size_bytes = get_repo_size(repository);
            self.repo_size = humanize_size(self.size_bytes);
        }
        if needed.has(Needed::LANGUAGE) {
            self.languages = get_languages(repository);
            self.top_lang =
                self.languages.first().map(|(name, _)| name.clone()).unwrap_or_default();
        }
        if needed.has(Needed::TRACKING) {
            let Tracking { upstream, ahead, behind, gone } = get_tracking(repository);
            (self.upstream, self.ahead, self.behind) = (upstream, ahead, behind);
            self.upstream_gone = gone;
        }
        if needed.has(Needed::FETCHED) {
            self.fetched = get_fetched(repository);
            self.fetched_age = self.fetched.map(get_age).unwrap_or_default();
        }
        if needed.has(Needed::UNPUSHED) {
            self.unpushed = get_unpushed(repository).map(|n| n.to_string()).unwrap_or_default();
        }
        if needed.has(Needed::TAGS) {
            self.has_commits = repository.head().is_ok();
            let Tags { all, current, tag } = get_tags(repository);
            (self.all_tags, self.current_tags) = (all, current);
            self.has_tag = tag.is_some();
            self.tag = tag.unwrap_or_else(|| UNTAGGED.to_string());
        }
        if needed.has(Needed::RELEASE) {
            self.has_commits = repository.head().is_ok();
            let release = get_release(repository);
            self.has_release = release.is_some();
            (self.release, self.unreleased) = release
                .map(|(tag, commits)| (tag, commits.to_string()))
                .unwrap_or_else(|| (UNTAGGED.to_string(), String::new()));
        }
        if needed.has(Needed::STATE) {
            self.repo_state = get_repo_state(repository);
            self.is_shallow = get_shallow(repository);
        }
        if needed.has(Needed::USER) {
            (self.user_name, self.user_email) = get_user(repository);
        }
        if needed.has(Needed::COUNTS) {
            self.remote_count = get_remote_count(repository);
            self.tag_count = get_tag_count(repository);
            self.worktree_count = get_worktree_count(repository);
            self.stash_count = get_stash_count(repository);
        }
        if needed.has(Needed::COMMIT) || needed.has(Needed::SUMMARY) {
            let head_commit = repository.head().ok().and_then(|h| h.peel_to_commit().ok());
            let head_commit = head_commit.as_ref();
            if needed.has(Needed::COMMIT) {
                (self.commit_hash, self.author_name, self.author_email) =
                    get_current_commit_info(head_commit);
                (self.relative_time, self.relative_time_combined) = get_relative_time(head_commit);
                self.absolute_time = get_absolute_time(head_commit);
                self.timestamp = head_commit.map(|commit| commit.time().seconds());
            }
            if needed.has(Needed::SUMMARY) {
                self.commit_summary = get_commit_summary(head_commit);
            }
        }
    }
}
