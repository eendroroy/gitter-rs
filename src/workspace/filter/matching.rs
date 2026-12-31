//! Whether a repository matches a filter, and what must be known about it for that.

use super::Expression;
use super::clause::{FilterCondition, FilterType, ParsedFilter};
use crate::print_warn;
use crate::repository::needed::Needed;
use crate::repository::properties::Properties;
use crate::style::one_line;
use chrono::{DateTime, Duration, Local, NaiveDateTime, Utc};

impl ParsedFilter {
    fn matches(&self, repo_prop: &Properties) -> bool {
        let matched = match &self.filter_type {
            FilterType::Path => self.evaluate_condition(&repo_prop.relative_path),
            FilterType::Name => self.evaluate_condition(&repo_prop.name),
            FilterType::Branch => self.evaluate_condition(&repo_prop.branch),
            FilterType::Branches => self.matches_any(&repo_prop.local_branches),
            FilterType::Default => repo_prop.is_on_default(),
            FilterType::Dirty => repo_prop.is_dirty,
            FilterType::Changes => self.evaluate_count(repo_prop.changes.parse().ok()),
            FilterType::Bare => repo_prop.is_bare,
            FilterType::Shallow => repo_prop.is_shallow,
            FilterType::Language => self.evaluate_condition(&repo_prop.top_lang),
            // Without an upstream there is no count, so nothing matches.
            FilterType::Ahead => self.evaluate_count(repo_prop.ahead.parse().ok()),
            FilterType::Behind => self.evaluate_count(repo_prop.behind.parse().ok()),
            FilterType::Unpushed => self.evaluate_count(repo_prop.unpushed.parse().ok()),
            FilterType::Tags => self.matches_any(&repo_prop.all_tags),
            FilterType::Tag if repo_prop.has_tag => self.matches_any(&repo_prop.current_tags),
            FilterType::Tag if self.condition == FilterCondition::Any => false,
            FilterType::Tag => self.evaluate_condition(&repo_prop.tag),
            // Without a tag, nobody knows whether there are releases at all.
            FilterType::Unreleased => self.evaluate_count(repo_prop.unreleased.parse().ok()),
            FilterType::Release if self.condition == FilterCondition::Any => repo_prop.has_release,
            FilterType::Release => self.evaluate_condition(&repo_prop.release),
            FilterType::Upstream if self.condition == FilterCondition::Exact("gone".into()) => {
                !repo_prop.upstream_gone.is_empty()
            }
            FilterType::Upstream => self.evaluate_condition(&repo_prop.upstream),
            FilterType::Label if repo_prop.labels.is_empty() => self.evaluate_condition(""),
            FilterType::Label => self.matches_any(&repo_prop.labels),
            FilterType::Worktree => self.evaluate_condition(&repo_prop.main_name),
            FilterType::Stash => self.evaluate_count(Some(repo_prop.stash_count)),
            FilterType::State => self.evaluate_condition(&repo_prop.repo_state),
            FilterType::Remote if repo_prop.remotes.is_empty() => self.evaluate_condition(""),
            FilterType::Remote => {
                repo_prop.remotes.iter().any(|r| self.evaluate_condition(&r.fetch_url))
            }
            FilterType::Author => {
                self.evaluate_condition(&repo_prop.author_name)
                    || self.evaluate_condition(&repo_prop.author_email)
            }
            FilterType::User => {
                self.evaluate_condition(&repo_prop.user_name)
                    || self.evaluate_condition(&repo_prop.user_email)
            }
            FilterType::Has => match &self.condition {
                FilterCondition::Exact(path) => repo_prop.has_path(path),
                _ => false,
            },
            FilterType::Active => {
                let commit_time =
                    match ParsedFilter::parse_with_system_offset(&repo_prop.absolute_time) {
                        Some(dt) => dt,
                        _ => {
                            let name = one_line(&repo_prop.name);
                            if repo_prop.repo_path.as_os_str().is_empty() {
                                print_warn!("{name} is not cloned yet, so its age is unknown");
                            } else if repo_prop.absolute_time.is_empty() {
                                print_warn!("{name} has no commits, so its age is unknown");
                            } else {
                                print_warn!("{name} has a commit without a valid time");
                            }
                            return false;
                        }
                    };
                self.evaluate_age(commit_time)
            }
            // Usually it is not known, for example after cloning, so there is no warning.
            FilterType::Fetched => repo_prop
                .fetched
                .and_then(|seconds| DateTime::from_timestamp(seconds, 0))
                .is_some_and(|time| self.evaluate_age(time)),
        };

        if self.negate { !matched } else { matched }
    }

    fn matches_any(&self, texts: &[String]) -> bool {
        texts.iter().any(|text| self.evaluate_condition(text))
    }

    fn evaluate_condition(&self, target_string: &str) -> bool {
        match &self.condition {
            FilterCondition::Exact(s) => target_string == s,
            FilterCondition::StartsWith(s) => target_string.starts_with(s),
            FilterCondition::EndsWith(s) => target_string.ends_with(s),
            FilterCondition::Contains(s) => target_string.contains(s),
            FilterCondition::Any => !target_string.is_empty(),
            _ => false,
        }
    }

    fn evaluate_age(&self, time: DateTime<Utc>) -> bool {
        let age = Utc::now().signed_duration_since(time);
        match &self.condition {
            FilterCondition::ActiveLessThan(duration) => age < *duration,
            FilterCondition::ActiveGreaterThan(duration) => age > *duration,
            FilterCondition::ActiveExact(duration) => {
                let tolerance = Duration::minutes(1);
                age >= *duration - tolerance && age <= *duration + tolerance
            }
            _ => false,
        }
    }

    fn evaluate_count(&self, count: Option<usize>) -> bool {
        count.is_some_and(|count| match self.condition {
            FilterCondition::CountMoreThan(n) => count > n,
            FilterCondition::CountLessThan(n) => count < n,
            FilterCondition::CountExact(n) => count == n,
            _ => false,
        })
    }

    fn parse_with_system_offset(s: &str) -> Option<DateTime<Utc>> {
        let naive = NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").ok()?;
        let local_offset = *Local::now().offset();
        let local_dt = naive.and_local_timezone(local_offset).single()?;
        Some(local_dt.with_timezone(&Utc))
    }
}

impl Expression {
    pub fn needed(&self) -> Needed {
        match self {
            Expression::Filter(f) => match f.filter_type {
                FilterType::Branch => Needed::BRANCH,
                FilterType::Branches => Needed::LOCAL_BRANCHES,
                FilterType::Default => Needed::BRANCH | Needed::DEFAULT_BRANCH,
                FilterType::Dirty | FilterType::Changes => Needed::DIRTY,
                FilterType::Language => Needed::LANGUAGE,
                FilterType::Active | FilterType::Author => Needed::COMMIT,
                FilterType::User => Needed::USER,
                FilterType::Ahead | FilterType::Behind | FilterType::Upstream => Needed::TRACKING,
                FilterType::Unpushed => Needed::UNPUSHED,
                FilterType::Tag | FilterType::Tags => Needed::TAGS,
                FilterType::Release | FilterType::Unreleased => Needed::RELEASE,
                FilterType::Fetched => Needed::FETCHED,
                FilterType::Label => Needed::LABELS,
                FilterType::Stash => Needed::COUNTS,
                FilterType::State | FilterType::Shallow => Needed::STATE,
                FilterType::Remote => Needed::REMOTE,
                FilterType::Path
                | FilterType::Name
                | FilterType::Bare
                | FilterType::Worktree
                | FilterType::Has => Needed::NONE,
            },
            Expression::Not(expr) => expr.needed(),
            Expression::And(l, r) | Expression::Or(l, r) => l.needed() | r.needed(),
        }
    }

    pub fn evaluate(&self, repo_prop: &Properties) -> bool {
        match self {
            Expression::Filter(f) => f.matches(repo_prop),
            Expression::Not(expr) => !expr.evaluate(repo_prop),
            Expression::And(left, right) => left.evaluate(repo_prop) && right.evaluate(repo_prop),
            Expression::Or(left, right) => left.evaluate(repo_prop) || right.evaluate(repo_prop),
        }
    }
}
