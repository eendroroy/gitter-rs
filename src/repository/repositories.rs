use crate::repository::filter_repositories::Filter;
use crate::repository::helper::{
    BARE, DIRTY, Remote, SHALLOW, Tracking, get_absolute_path, get_absolute_time, get_bare,
    get_branch_count, get_branch_name, get_commit_count, get_commit_summary, get_contributor_count,
    get_current_branch, get_current_commit_info, get_dirty, get_languages, get_main_repo,
    get_relative_path, get_relative_time, get_remote_count, get_remotes, get_repo_name,
    get_repo_size, get_repo_state, get_shallow, get_stash_count, get_tag_count, get_tracking,
    get_unpushed, get_user, get_worktree_count,
};
use crate::repository::needed::Needed;
use crate::repository::open::open;
use crate::repository::sort::sort_key;
use crate::repository::units::{age_unit, humanize_size};
use crate::style::{display_width, one_line};
use std::cmp::max;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

const MAX_CONCURRENT_TASKS: usize = 20;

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
    pub remotes: Vec<Remote>, // all of them; the three fields above describe the first
    pub name: String,
    pub branch: String,
    // `branch` alone cannot tell these apart: a real branch may be named "detached".
    pub on_branch: bool,
    pub is_detached: bool,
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
    pub is_bare: bool,
    pub top_lang: String,
    pub languages: Vec<(String, usize)>, // with their lines of code, most first
    pub upstream: String,
    pub ahead: String,
    pub behind: String,
    pub upstream_gone: String, // configured, but it does not exist
    pub unpushed: String,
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

/// The labels of the metafile, by the path of the repository.
pub type Labels = HashMap<PathBuf, Vec<String>>;

/// Stands for a value that a repository does not have, in info lines.
const MISSING: &str = "-";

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

    /// A copy for output that people read. Names, messages and addresses come from others, and must
    /// not control the terminal. Commands, filters and JSON need the real ones.
    pub fn shown(&self) -> Self {
        let mut shown = self.clone();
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
            &mut shown.branch,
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

    /// The branch as info lines show it.
    pub fn branch_text(&self) -> &str {
        if self.on_branch || self.is_detached {
            &self.branch
        } else {
            "no commits"
        }
    }

    #[inline]
    pub fn dirty_marker(&self) -> &'static str {
        if self.is_dirty { DIRTY } else { "" }
    }

    #[inline]
    pub fn bare_marker(&self) -> &'static str {
        if self.is_bare { BARE } else { "" }
    }

    #[inline]
    pub fn shallow_marker(&self) -> &'static str {
        if self.is_shallow { SHALLOW } else { "" }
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
    fn unread(path: &Path, base_path: &Path) -> Self {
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
            (self.remote_name, self.remote_fetch, self.remote_push) =
                (first.name, first.fetch_url, first.push_url);
        }
        if needed.has(Needed::BRANCH) {
            self.on_branch = get_branch_name(repository).is_some();
            self.branch = get_current_branch(repository);
            self.is_detached = repository.head_detached().unwrap_or(false);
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
            self.is_dirty = get_dirty(repository);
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
        if needed.has(Needed::UNPUSHED) {
            self.unpushed = get_unpushed(repository).map(|n| n.to_string()).unwrap_or_default();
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

/// Widths of a column of ages: of the last unit, and of all that comes before it.
#[derive(Debug, Default, Clone, Copy)]
pub struct AgeWidths {
    pub number: usize,
    pub unit: usize,
}

impl AgeWidths {
    fn fit(&mut self, age: &str) {
        let unit = display_width(age_unit(age));
        self.unit = max(self.unit, unit);
        self.number = max(self.number, display_width(age) - unit);
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct PropertyLengths {
    pub repo: usize,
    pub absolute_path: usize,
    pub relative_path: usize,
    pub nesting: usize,
    pub repo_size: usize,
    pub remote_name: usize,
    pub remote_fetch: usize,
    pub remote_push: usize,
    pub name: usize,
    pub branch: usize,
    pub branch_count: usize,
    pub commit_hash: usize,
    pub commit_count: usize,
    pub author_name: usize,
    pub author_email: usize,
    pub relative_time: AgeWidths,
    pub relative_time_combined: AgeWidths,
    pub absolute_time: usize,
    pub dirty: usize,
    pub bare: usize,
    pub top_lang: usize,
    pub upstream: usize,
    pub ahead: usize,
    pub behind: usize,
    pub unpushed: usize,
    pub repo_state: usize,
    pub shallow: usize,
    pub user_name: usize,
    pub user_email: usize,
    pub commit_summary: usize,
    pub remote_count: usize,
    pub tag_count: usize,
    pub worktree_count: usize,
    pub stash_count: usize,
    pub labels: usize,
    pub main_name: usize,
}

/// A repository that is there, but that could not be read.
#[derive(Debug, Clone)]
pub struct Unreadable {
    /// Only where it is.
    pub props: Properties,
    /// Completes a sentence that starts with its path.
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct Repositories {
    pub props: Vec<Properties>,
    /// Without a filter, or if the filter matched before reading failed.
    pub unreadable: Vec<Unreadable>,
    /// Those for which the filter could not be checked.
    pub undecided: Vec<Unreadable>,
    pub total: usize, // before filtering
    pub lens: PropertyLengths,
}

/// Runs `work` over `items` on the blocking pool with bounded concurrency; result order is
/// unspecified. `path` tells which repository an item is about.
async fn run_bounded<T, F>(
    items: Vec<T>,
    base_path: &Path,
    path: fn(&T) -> &Path,
    work: F,
) -> (Vec<Properties>, Vec<Unreadable>)
where
    T: Send + 'static,
    F: Fn(T) -> Result<Properties, String> + Send + Sync + 'static,
{
    let work = Arc::new(work);
    let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_TASKS));
    let mut tasks = JoinSet::new();
    let mut read = Vec::with_capacity(items.len());

    for item in items {
        let work = Arc::clone(&work);
        let sem = Arc::clone(&semaphore);

        tasks.spawn(async move {
            let _permit = sem.acquire_owned().await.expect("nothing closes the semaphore");
            let repo_path = path(&item).to_path_buf();
            let result = tokio::task::spawn_blocking(move || work(item)).await;
            (repo_path, result.unwrap_or_else(|e| Err(format!("cannot be read: {e}"))))
        });
    }

    let mut unreadable = Vec::new();
    while let Some(result) = tasks.join_next().await {
        match result.expect("a panic of `work` is already an error") {
            (_, Ok(props)) => read.push(props),
            (path, Err(reason)) => unreadable.push(Unreadable {
                props: Properties::unread(&path, base_path),
                reason,
            }),
        }
    }
    unreadable.sort_by_cached_key(|failure| (failure.props.nesting, failure.props.repo()));
    (read, unreadable)
}

impl Repositories {
    /// Cheap fields needed by the filter are computed first; the rest (`display`) only for repositories that pass.
    pub async fn new(
        repositories: Vec<PathBuf>,
        path: &Path,
        filter: Option<&Filter>,
        display: Needed,
        labels: Labels,
    ) -> Self {
        let base_path = path.to_owned();
        let first = filter.map_or(display, Filter::needed);

        let (mut props, mut unreadable) =
            run_bounded(repositories, path, PathBuf::as_path, move |repo| {
                let mut props = Properties::new(&repo, &base_path, first)?;
                props.labels = labels.get(&repo).cloned().unwrap_or_default();
                Ok(props)
            })
            .await;

        let total = props.len() + unreadable.len();
        let mut undecided = Vec::new();
        if let Some(filter) = filter {
            undecided = std::mem::take(&mut unreadable);
            props.retain(|p| filter.matches(p));
        }

        let remaining = display.without(first);
        if !remaining.is_empty() {
            let failed;
            (props, failed) = run_bounded(
                props,
                path,
                |props| &props.repo_path,
                move |mut p| p.extend(remaining).map(|()| p),
            )
            .await;
            unreadable.extend(failed);
        }

        Self {
            props,
            unreadable,
            undecided,
            total,
            lens: PropertyLengths::default(),
        }
    }

    pub fn sort(&mut self, template: &str, reverse: bool) {
        self.props.sort_by_cached_key(|p| sort_key(template, p));

        if reverse {
            self.props.reverse();
        }
    }

    pub fn compute_lengths(&mut self) {
        let digit_len = |mut n: usize| {
            let mut digits = 1;
            while n >= 10 {
                n /= 10;
                digits += 1;
            }
            digits
        };

        self.props.iter().map(Properties::shown).for_each(|s| {
            self.lens.repo = max(self.lens.repo, display_width(&s.shown_repo()));
            self.lens.absolute_path = max(self.lens.absolute_path, display_width(&s.absolute_path));
            self.lens.relative_path = max(self.lens.relative_path, display_width(&s.relative_path));
            self.lens.nesting = max(self.lens.nesting, digit_len(s.nesting));
            self.lens.repo_size = max(self.lens.repo_size, display_width(or_missing(&s.repo_size)));
            self.lens.remote_name =
                max(self.lens.remote_name, display_width(or_missing(&s.remote_name)));
            self.lens.remote_fetch =
                max(self.lens.remote_fetch, display_width(or_missing(&s.remote_fetch)));
            self.lens.remote_push =
                max(self.lens.remote_push, display_width(or_missing(&s.remote_push)));
            self.lens.name = max(self.lens.name, display_width(&s.name));
            self.lens.branch = max(self.lens.branch, display_width(s.branch_text()));
            self.lens.branch_count = max(self.lens.branch_count, digit_len(s.branch_count));
            self.lens.commit_hash =
                max(self.lens.commit_hash, display_width(or_missing(&s.commit_hash)));
            self.lens.commit_count = max(self.lens.commit_count, digit_len(s.commit_count));
            self.lens.author_name =
                max(self.lens.author_name, display_width(or_missing(&s.author_name)));
            self.lens.author_email =
                max(self.lens.author_email, display_width(or_missing(&s.author_email)));
            self.lens.relative_time.fit(or_missing(&s.relative_time));
            self.lens.relative_time_combined.fit(or_missing(&s.relative_time_combined));
            self.lens.absolute_time =
                max(self.lens.absolute_time, display_width(or_missing(&s.absolute_time)));
            self.lens.dirty = max(self.lens.dirty, display_width(s.dirty_marker()));
            self.lens.bare = max(self.lens.bare, display_width(s.bare_marker()));
            self.lens.top_lang = max(self.lens.top_lang, display_width(or_missing(&s.top_lang)));
            self.lens.upstream = max(self.lens.upstream, display_width(or_missing(&s.upstream)));
            self.lens.ahead = max(self.lens.ahead, display_width(or_missing(&s.ahead)));
            self.lens.behind = max(self.lens.behind, display_width(or_missing(&s.behind)));
            self.lens.unpushed = max(self.lens.unpushed, display_width(or_missing(&s.unpushed)));
            self.lens.repo_state = max(self.lens.repo_state, display_width(&s.repo_state));
            self.lens.shallow = max(self.lens.shallow, display_width(s.shallow_marker()));
            self.lens.user_name = max(self.lens.user_name, display_width(or_missing(&s.user_name)));
            self.lens.user_email =
                max(self.lens.user_email, display_width(or_missing(&s.user_email)));
            self.lens.commit_summary =
                max(self.lens.commit_summary, display_width(or_missing(&s.commit_summary)));
            self.lens.remote_count = max(self.lens.remote_count, digit_len(s.remote_count));
            self.lens.tag_count = max(self.lens.tag_count, digit_len(s.tag_count));
            self.lens.worktree_count = max(self.lens.worktree_count, digit_len(s.worktree_count));
            self.lens.main_name = max(self.lens.main_name, display_width(or_missing(&s.main_name)));
            self.lens.labels = max(self.lens.labels, display_width(or_missing(&s.labels_text())));
            self.lens.stash_count = max(self.lens.stash_count, digit_len(s.stash_count));
        });
    }
}
