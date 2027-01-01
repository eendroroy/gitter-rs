//! One clause of a filter, such as `!name:api+`.

use crate::repository::units::parse_duration_string;
use chrono::Duration;
use std::path::{Component, Path};

/// Whether `current` opens a quoted part of a clause. It does so only after `:` or `+`, so
/// `O'Brien` stays literal.
pub fn opens_quote(previous: char, current: char) -> bool {
    matches!(current, '"' | '\'') && matches!(previous, ':' | '+')
}

/// Whether a path names something in the directory that it is relative to.
fn is_inside(path: &str) -> bool {
    let mut parts = Path::new(path).components().filter(|part| *part != Component::CurDir);
    parts.clone().next().is_some() && parts.all(|part| matches!(part, Component::Normal(_)))
}

/// The value of a filter clause without its quotes.
struct FilterValue {
    text: String,
    /// The value starts or ends with an unquoted `+`, the wildcard. It is still part of `text`.
    leading: bool,
    trailing: bool,
}

impl FilterValue {
    /// Reads the text after the first `:` of a clause, where every quote is known to be closed.
    fn parse(value: &str) -> Self {
        let mut text = String::new();
        let mut trailing = false;
        let mut previous = ':';
        let mut chars = value.chars();
        while let Some(c) = chars.next() {
            if opens_quote(previous, c) {
                text.extend(chars.by_ref().take_while(|&quoted| quoted != c));
                trailing = false;
            } else {
                text.push(c);
                trailing = c == '+';
            }
            previous = c;
        }
        FilterValue {
            text,
            leading: value.starts_with('+'),
            trailing,
        }
    }

    fn condition(&self) -> FilterCondition {
        let text = self.text.as_str();
        if self.leading && self.trailing && text.len() > 2 {
            FilterCondition::Contains(text[1..text.len() - 1].to_string())
        } else if self.leading && text.len() > 1 {
            FilterCondition::EndsWith(text[1..].to_string())
        } else if self.trailing && text.len() > 1 {
            FilterCondition::StartsWith(text[..text.len() - 1].to_string())
        } else {
            FilterCondition::Exact(text.to_string())
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum FilterType {
    Path,
    Name,
    Branch,
    Branches,
    Default,
    Dirty,
    Changes,
    Bare,
    Shallow,
    Language,
    Active,
    Fetched,
    Ahead,
    Behind,
    Unpushed,
    Tag,
    Tags,
    Release,
    Unreleased,
    Upstream,
    Label,
    Worktree,
    Stash,
    State,
    Remote,
    Author,
    User,
    Has,
}

impl FilterType {
    pub fn from_prefix(prefix: &str) -> Option<Self> {
        Some(match prefix {
            "path" => FilterType::Path,
            "name" => FilterType::Name,
            "branch" => FilterType::Branch,
            "branches" => FilterType::Branches,
            "default" => FilterType::Default,
            "active" => FilterType::Active,
            "fetched" => FilterType::Fetched,
            "dirty" => FilterType::Dirty,
            "changes" => FilterType::Changes,
            "bare" => FilterType::Bare,
            "shallow" => FilterType::Shallow,
            "language" => FilterType::Language,
            "ahead" => FilterType::Ahead,
            "behind" => FilterType::Behind,
            "unpushed" => FilterType::Unpushed,
            "tag" => FilterType::Tag,
            "tags" => FilterType::Tags,
            "release" => FilterType::Release,
            "unreleased" => FilterType::Unreleased,
            "upstream" => FilterType::Upstream,
            "worktree" => FilterType::Worktree,
            "label" => FilterType::Label,
            "stash" => FilterType::Stash,
            "state" => FilterType::State,
            "remote" => FilterType::Remote,
            "author" => FilterType::Author,
            "user" => FilterType::User,
            "has" => FilterType::Has,
            _ => return None,
        })
    }
}

#[derive(Debug, PartialEq)]
pub enum FilterCondition {
    Exact(String),
    StartsWith(String),
    EndsWith(String),
    Contains(String),
    ActiveLessThan(Duration),
    ActiveGreaterThan(Duration),
    ActiveExact(Duration),
    CountMoreThan(usize),
    CountLessThan(usize),
    CountExact(usize),
    Any,
}

#[derive(Debug, PartialEq)]
pub struct ParsedFilter {
    pub filter_type: FilterType,
    pub condition: FilterCondition,
    pub negate: bool,
}

impl ParsedFilter {
    pub fn parse(filter_clause: &str) -> Option<Self> {
        let mut negate = false;
        let mut clause = filter_clause;

        if clause.starts_with('!') {
            negate = true;
            clause = &clause[1..];
        }

        let (prefix, value_str) = clause.split_once(':')?;
        let prefix = prefix.trim();
        let value = FilterValue::parse(value_str);
        let value_str = value.text.as_str();

        let filter_type = FilterType::from_prefix(prefix)?;

        let condition = if matches!(
            filter_type,
            FilterType::Default | FilterType::Dirty | FilterType::Bare | FilterType::Shallow
        ) {
            // `default:main` looks as if it would ask for a name, and `dirty:no` for the opposite.
            value_str.is_empty().then_some(FilterCondition::Any)?
        } else if matches!(filter_type, FilterType::Active | FilterType::Fetched) {
            let (op, duration_str) = if let Some(stripped) = value_str.strip_prefix('<') {
                (Some('<'), stripped)
            } else if let Some(stripped) = value_str.strip_prefix('>') {
                (Some('>'), stripped)
            } else {
                (None, value_str)
            };

            let duration = parse_duration_string(duration_str)?;

            match op {
                Some('<') => FilterCondition::ActiveLessThan(duration),
                Some('>') => FilterCondition::ActiveGreaterThan(duration),
                None => FilterCondition::ActiveExact(duration),
                _ => return None,
            }
        } else if matches!(
            filter_type,
            FilterType::Ahead
                | FilterType::Behind
                | FilterType::Unpushed
                | FilterType::Unreleased
                | FilterType::Changes
                | FilterType::Stash
        ) {
            if value_str.is_empty() {
                FilterCondition::CountMoreThan(0)
            } else if let Some(n) = value_str.strip_prefix('>') {
                FilterCondition::CountMoreThan(n.parse().ok()?)
            } else if let Some(n) = value_str.strip_prefix('<') {
                FilterCondition::CountLessThan(n.parse().ok()?)
            } else {
                FilterCondition::CountExact(value_str.parse().ok()?)
            }
        } else if matches!(
            filter_type,
            FilterType::Branches
                | FilterType::State
                | FilterType::Tag
                | FilterType::Tags
                | FilterType::Release
                | FilterType::Upstream
                | FilterType::Label
                | FilterType::Worktree
                | FilterType::User
        ) && value_str.is_empty()
        {
            FilterCondition::Any
        } else if filter_type == FilterType::Has {
            match value.condition() {
                FilterCondition::Exact(path) if is_inside(&path) => FilterCondition::Exact(path),
                _ => return None, // also a pattern, which may get a meaning later
            }
        } else if filter_type == FilterType::Path {
            // As in the output, where paths start with it.
            let plain = |path: String| path.strip_prefix("./").map(str::to_string).unwrap_or(path);
            match value.condition() {
                FilterCondition::Exact(path) => FilterCondition::Exact(plain(path)),
                FilterCondition::StartsWith(path) => FilterCondition::StartsWith(plain(path)),
                other => other,
            }
        } else {
            value.condition()
        };

        Some(ParsedFilter { filter_type, condition, negate })
    }
}
