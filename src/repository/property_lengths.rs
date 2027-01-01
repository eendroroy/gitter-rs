//! How wide the columns of the details must be.

use crate::repository::properties::Properties;
use crate::repository::shown::or_missing;
use crate::repository::units::age_unit;
use crate::style::display_width;
use std::cmp::max;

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
    pub remote_web: usize,
    pub name: usize,
    pub branch: usize,
    pub default_branch: usize,
    pub branch_count: usize,
    pub commit_hash: usize,
    pub commit_count: usize,
    pub author_name: usize,
    pub author_email: usize,
    pub relative_time: AgeWidths,
    pub relative_time_combined: AgeWidths,
    pub fetched_age: AgeWidths,
    pub absolute_time: usize,
    pub dirty: usize,
    pub changes: usize,
    pub bare: usize,
    pub top_lang: usize,
    pub upstream: usize,
    pub ahead: usize,
    pub behind: usize,
    pub unpushed: usize,
    pub tag: usize,
    pub release: usize,
    pub unreleased: usize,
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

impl PropertyLengths {
    /// Makes room for `s`, which is what `Properties::shown` returns.
    pub fn fit(&mut self, s: &Properties) {
        let digit_len = |mut n: usize| {
            let mut digits = 1;
            while n >= 10 {
                n /= 10;
                digits += 1;
            }
            digits
        };

        self.repo = max(self.repo, display_width(&s.shown_repo()));
        self.absolute_path = max(self.absolute_path, display_width(&s.absolute_path));
        self.relative_path = max(self.relative_path, display_width(&s.relative_path));
        self.nesting = max(self.nesting, digit_len(s.nesting));
        self.repo_size = max(self.repo_size, display_width(or_missing(&s.repo_size)));
        self.remote_name = max(self.remote_name, display_width(or_missing(&s.remote_name)));
        self.remote_fetch = max(self.remote_fetch, display_width(or_missing(&s.remote_fetch)));
        self.remote_push = max(self.remote_push, display_width(or_missing(&s.remote_push)));
        self.remote_web = max(self.remote_web, display_width(or_missing(&s.remote_web)));
        self.name = max(self.name, display_width(&s.name));
        self.branch = max(self.branch, display_width(s.branch_text()));
        self.default_branch =
            max(self.default_branch, display_width(or_missing(&s.default_branch)));
        self.branch_count = max(self.branch_count, digit_len(s.branch_count));
        self.commit_hash = max(self.commit_hash, display_width(or_missing(&s.commit_hash)));
        self.commit_count = max(self.commit_count, digit_len(s.commit_count));
        self.author_name = max(self.author_name, display_width(or_missing(&s.author_name)));
        self.author_email = max(self.author_email, display_width(or_missing(&s.author_email)));
        self.relative_time.fit(or_missing(&s.relative_time));
        self.relative_time_combined.fit(or_missing(&s.relative_time_combined));
        self.fetched_age.fit(or_missing(&s.fetched_age));
        self.absolute_time = max(self.absolute_time, display_width(or_missing(&s.absolute_time)));
        self.dirty = max(self.dirty, display_width(s.dirty_marker()));
        self.changes = max(self.changes, display_width(or_missing(&s.changes)));
        self.bare = max(self.bare, display_width(s.bare_marker()));
        self.top_lang = max(self.top_lang, display_width(or_missing(&s.top_lang)));
        self.upstream = max(self.upstream, display_width(or_missing(&s.upstream)));
        self.ahead = max(self.ahead, display_width(or_missing(&s.ahead)));
        self.behind = max(self.behind, display_width(or_missing(&s.behind)));
        self.unpushed = max(self.unpushed, display_width(or_missing(&s.unpushed)));
        self.tag = max(self.tag, display_width(s.tag_text()));
        self.release = max(self.release, display_width(s.release_text()));
        self.unreleased = max(self.unreleased, display_width(or_missing(&s.unreleased)));
        self.repo_state = max(self.repo_state, display_width(&s.repo_state));
        self.shallow = max(self.shallow, display_width(s.shallow_marker()));
        self.user_name = max(self.user_name, display_width(or_missing(&s.user_name)));
        self.user_email = max(self.user_email, display_width(or_missing(&s.user_email)));
        self.commit_summary =
            max(self.commit_summary, display_width(or_missing(&s.commit_summary)));
        self.remote_count = max(self.remote_count, digit_len(s.remote_count));
        self.tag_count = max(self.tag_count, digit_len(s.tag_count));
        self.worktree_count = max(self.worktree_count, digit_len(s.worktree_count));
        self.main_name = max(self.main_name, display_width(or_missing(&s.main_name)));
        self.labels = max(self.labels, display_width(or_missing(&s.labels_text())));
        self.stash_count = max(self.stash_count, digit_len(s.stash_count));
    }
}
