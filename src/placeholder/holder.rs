use crate::STYLE;
use crate::repository::properties::Properties;
use crate::repository::property_lengths::{AgeWidths, PropertyLengths};
use crate::repository::shown::or_missing;
use crate::repository::units::age_unit;
use crate::style::{ComponentStyle, padding};
use regex::Captures;
use std::cmp::min;
use std::sync::LazyLock;

type ValueFn = Box<dyn Fn(&Properties, Option<&Captures>) -> String + Send + Sync>;
type StatusFn =
    Box<dyn Fn(&Properties, Option<&Captures>, Option<&PropertyLengths>) -> String + Send + Sync>;

pub struct Holder {
    pub tag: String,
    pub value: ValueFn,
    pub status: StatusFn,
}

fn apply_style(value: &str, width: Option<usize>, style: Option<&ComponentStyle>) -> String {
    let padding = padding(value, width.unwrap_or(0));
    if value.trim().is_empty() {
        return format!("{value}{padding}");
    }
    let styled = style.map_or(value.to_string(), |s| s.apply(value));
    if style.is_some_and(|s| s.right_align) {
        format!("{padding}{styled}")
    } else {
        format!("{styled}{padding}")
    }
}

/// Like `apply_style`, for a value that shows as `-` when the repository has none.
fn apply_optional(value: &str, width: Option<usize>, style: &ComponentStyle) -> String {
    if !value.is_empty() {
        return apply_style(value, width, Some(style));
    }
    let missing = ComponentStyle {
        right_align: style.right_align,
        ..STYLE.missing.clone()
    };
    apply_style(or_missing(value), width, Some(&missing))
}

/// Lines up the units of ages by their first letter: `30 h` above ` 8 mi`.
fn apply_age_style(age: &str, widths: Option<AgeWidths>) -> String {
    let widths = widths.unwrap_or_default();
    let gap = if age.is_empty() {
        String::new()
    } else {
        padding(age_unit(age), widths.unit)
    };
    let width = widths.number + widths.unit - gap.len();
    apply_optional(age, Some(width), &STYLE.relative_time) + &gap
}

macro_rules! create_holder {
    (
        $tag:expr,
        $full_tag:expr,
        $desc:expr,

        |$props_v:ident, $idx_v:ident| $value_body:expr,
        |$props_s:ident, $idx_s:ident, $lens_s:ident| $status_body:expr $(,)?
    ) => {
        Holder {
            tag: $tag.to_string(),
            value: Box::new(move |$props_v, $idx_v| $value_body),
            status: Box::new(move |$props_s, $idx_s, $lens_s| $status_body),
        }
    };
}

macro_rules! define_holders {
    (
        $(
            {
                $tag:literal, $full_tag:literal, $desc:literal,

                |$props_v:ident, $idx_v:ident| $value_body:expr,
                |$props_s:ident, $idx_s:ident, $lens_s:ident| $status_body:expr $(,)?
            }
        )*
    ) => {
        pub static HOLDERS: LazyLock<Vec<Holder>> = LazyLock::new(|| {
            vec![
                $(
                    create_holder!(
                        $tag,
                        $full_tag,
                        $desc,

                        |$props_v, $idx_v| $value_body,
                        |$props_s, $idx_s, $lens_s| $status_body
                    ),
                )*
            ]
        });

        #[macro_export]
        macro_rules! placeholder_template {
            ($header:expr, $usage:expr, $literal:expr, $placeholder:expr, $tag_width:expr) => {{
                $crate::print!(
                    concat!(
                        "{header}Gitter Template Placeholders{header:#}\n\n",
                        "{usage}Usage:{usage:#}\n",
                        "  Use these tags in commands and templates. Each one is replaced with a detail of the repository.\n",
                        "  Example: {literal}gitter bash{literal:#} {placeholder}'echo {{_branch:n_}}'{placeholder:#}\n",
                        "  In an info line, a missing value is shown as `-`.\n\n",
                        "{header}Available Placeholders:{header:#}\n"
                    ),
                    header = $header,
                    usage = $usage,
                    literal = $literal,
                    placeholder = $placeholder
                );

                $(
                    let formatted_desc = $desc
                        .replace("{literal}", &$literal.to_string())
                        .replace("{literal:#}", "\x1b[0m");

                    $crate::println!(
                        "  {literal}{tag_val:<width$}{literal:#} {desc}",
                        literal = $literal,
                        tag_val = $full_tag,
                        width = $tag_width,
                        desc = formatted_desc
                    );
                )*
            }};
        }
    };
}

define_holders! {
    {
        "repo", "{_repo_}", "Path and name of the repository, relative to the working directory. Info lines show it with `./` in front.",

        |s, _c| s.repo(),
        |s, _c, l| {
            let repo = s.shown_repo();
            STYLE.repo(&repo) + &padding(&repo, l.map_or(0, |i| i.repo))
        }
    }
    {
        "remote:n", "{_remote:n_}", "Name of the remote",

        |s, _c| s.remote_name.clone(),
        |s, _c, l| apply_optional(&s.remote_name, l.map(|i| i.remote_name), &STYLE.remote_name)
    }
    {
        "remote:f", "{_remote:f_}", "Remote url (fetch url)",

        |s, _c| s.remote_fetch.clone(),
        |s, _c, l| apply_optional(&s.remote_fetch, l.map(|i| i.remote_fetch), &STYLE.remote_fetch)
    }
    {
        "remote:p", "{_remote:p_}", "Remote push url",

        |s, _c| s.remote_push.clone(),
        |s, _c, l| apply_optional(&s.remote_push, l.map(|i| i.remote_push), &STYLE.remote_push)
    }
    {
        "remote:w", "{_remote:w_}", "Web page of the remote, guessed from its url (empty for a local path).",

        |s, _c| s.remote_web.clone(),
        |s, _c, l| apply_optional(&s.remote_web, l.map(|i| i.remote_web), &STYLE.remote_fetch)
    }

    {
        "name", "{_name_}", "The simple name of the repository directory.",

        |s, _c| s.name.clone(),
        |s, _c, l| apply_style(&s.name, l.map(|i| i.name), Some(&STYLE.name))
    }

    {
        "path:r", "{_path:r_}", "Folder that contains the repository, relative to the working directory. Empty at the top.",

        |s, _c| s.relative_path.clone(),
        |s, _c, l| apply_style(&s.relative_path, l.map(|i| i.relative_path), Some(&STYLE.path))
    }

    {
        "path:a", "{_path:a_}", "Absolute path of the folder that contains the repository.",

        |s, _c| s.absolute_path.clone(),
        |s, _c, l| apply_style(&s.absolute_path, l.map(|i| i.absolute_path), Some(&STYLE.path))
    }

    {
        "nesting", "{_nesting_}", "Nesting level of the repository relative to Working Directory",

        |s, _c| s.nesting.to_string(),
        |s, _c, l| apply_style(&s.nesting.to_string(), l.map(|i| i.nesting), Some(&STYLE.nesting))
    }

    {
        "branch:n", "{_branch:n_}", "Name of the current branch.",

        |s, _c| s.branch.clone(),
        |s, _c, l| {
            let style = match s {
                _ if s.on_branch => &STYLE.branch,
                _ if s.is_detached => &STYLE.detached,
                _ => &STYLE.missing,
            };
            apply_style(s.branch_text(), l.map(|i| i.branch), Some(style))
        }
    }

    {
        "default", "{_default_}", "Default branch of the remote (empty if it is not known).",

        |s, _c| s.default_branch.clone(),
        |s, _c, l| apply_optional(&s.default_branch, l.map(|i| i.default_branch), &STYLE.branch)
    }

    {
        "branch:c", "{_branch:c_}", "Total number of branches.",

        |s, _c| s.branch_count.to_string(),
        |s, _c, l| apply_style(&s.branch_count.to_string(), l.map(|i| i.branch_count), Some(&STYLE.branch))
    }

    {
        "hash:f", "{_hash:f_}", "Full hash of the latest commit.",

        |s, _c| s.commit_hash.clone(),
        |s, _c, l| apply_optional(&s.commit_hash, l.map(|i| i.commit_hash), &STYLE.commit_hash)
    }

    {
        "hash", "{_hash:<n>_}", "A variable length commit SHA slice where 'n' is any integer. Ex: {literal}{_hash:12_}{literal:#} (12 characters)",

        |s, caps| {
            if let Some(c) = caps
                && let Some(len_match) = c.get(2)
                && let Ok(req_len) = len_match.as_str().parse::<usize>()
            {
                let target_len = min(req_len, s.commit_hash.len());
                return s.commit_hash[..target_len].to_string();
            }
            s.commit_hash.clone()
        },

        |s, caps, l| {
            if let Some(c) = caps
                && let Some(len_match) = c.get(2)
                && let Ok(req_len) = len_match.as_str().parse::<usize>()
            {
                let commit_len = min(req_len, s.commit_hash.len());
                let target_len = min(req_len, l.map(|i| i.commit_hash).unwrap_or(0));
                apply_optional(&s.commit_hash[..commit_len], Some(target_len), &STYLE.commit_hash)
            } else {
                apply_optional(&s.commit_hash, l.map(|i| i.commit_hash), &STYLE.commit_hash)
            }
        }
    }

    {
        "commit:c", "{_commit:c_}", "Total number of commits in current branch.",

        |s, _c| s.commit_count.to_string(),
        |s, _c, l| apply_style(&s.commit_count.to_string(), l.map(|i| i.commit_count), Some(&STYLE.commit_hash))
    }

    {
        "author:e", "{_author:e_}", "Email of the latest commit's author.",

        |s, _c| s.author_email.clone(),
        |s, _c, l| apply_optional(&s.author_email, l.map(|i| i.author_email), &STYLE.author_email)
    }

    {
        "author:n", "{_author:n_}", "Name of the latest commit's author.",

        |s, _c| s.author_name.clone(),
        |s, _c, l| apply_optional(&s.author_name, l.map(|i| i.author_name), &STYLE.author_name)
    }

    {
        "time:r", "{_time:r_}", "Age of the latest commit in one unit (e.g., '2 h').",

        |s, _c| s.relative_time.clone(),
        |s, _c, l| apply_age_style(&s.relative_time, l.map(|i| i.relative_time))
    }

    {
        "time:rc", "{_time:rc_}", "Age of the latest commit in more than one unit (e.g., '6 y 2 mo').",

        |s, _c| s.relative_time_combined.clone(),
        |s, _c, l| apply_age_style(&s.relative_time_combined, l.map(|i| i.relative_time_combined))
    }

    {
        "time:a", "{_time:a_}", "Date and time of the latest commit.",

        |s, _c| s.absolute_time.clone(),
        |s, _c, l| apply_optional(&s.absolute_time, l.map(|i| i.absolute_time), &STYLE.absolute_time)
    }

    {
        "dirty", "{_dirty_}", "Marker for uncommitted changes.",

        |s, _c| s.dirty_marker().to_string(),
        |s, _c, l| apply_style(s.dirty_marker(), l.map(|i| i.dirty), Some(&STYLE.dirty_style))
    }

    {
        "changes", "{_changes_}", "Number of files with uncommitted changes (empty for a bare repository).",

        |s, _c| s.changes.clone(),
        |s, _c, l| apply_optional(&s.changes, l.map(|i| i.changes), &STYLE.ahead_behind)
    }

    {
        "bare", "{_bare_}", "Marker for bare status.",

        |s, _c| s.bare_marker().to_string(),
        |s, _c, l| apply_style(s.bare_marker(), l.map(|i| i.bare), Some(&STYLE.bare_style))
    }

    {
        "size", "{_size_}", "Size of the repository",

        |s, _c| s.repo_size.to_string(),
        |s, _c, l| apply_optional(&s.repo_size, l.map(|i| i.repo_size), &STYLE.repo_size)
    }

    {
        "language", "{_language_}", "Top language used by the repository",

        |s, _c| s.top_lang.to_string(),
        |s, _c, l| apply_optional(&s.top_lang, l.map(|i| i.top_lang), &STYLE.top_lang)
    }

    {
        "labels", "{_labels_}", "Labels from the metafile, separated by commas.",

        |s, _c| s.labels_text(),
        |s, _c, l| apply_optional(&s.labels_text(), l.map(|i| i.labels), &STYLE.labels)
    }

    {
        "worktree", "{_worktree_}", "Name of the main repository of a linked worktree.",

        |s, _c| s.main_name.clone(),
        |s, _c, l| apply_optional(&s.main_name, l.map(|i| i.main_name), &STYLE.upstream)
    }

    {
        "upstream", "{_upstream_}", "Upstream tracking branch of HEAD (empty if none).",

        |s, _c| s.upstream.clone(),
        |s, _c, l| apply_optional(&s.upstream, l.map(|i| i.upstream), &STYLE.upstream)
    }

    {
        "ahead", "{_ahead_}", "Commits ahead of upstream (empty if no upstream).",

        |s, _c| s.ahead.clone(),
        |s, _c, l| apply_optional(&s.ahead, l.map(|i| i.ahead), &STYLE.ahead_behind)
    }

    {
        "behind", "{_behind_}", "Commits behind upstream (empty if no upstream).",

        |s, _c| s.behind.clone(),
        |s, _c, l| apply_optional(&s.behind, l.map(|i| i.behind), &STYLE.ahead_behind)
    }

    {
        "fetched:r", "{_fetched:r_}", "Time since the last fetch in one unit (empty if it is not known).",

        |s, _c| s.fetched_age.clone(),
        |s, _c, l| apply_age_style(&s.fetched_age, l.map(|i| i.fetched_age))
    }

    {
        "unpushed", "{_unpushed_}", "Commits of all local branches that are on no remote (empty for a mirror).",

        |s, _c| s.unpushed.clone(),
        |s, _c, l| apply_optional(&s.unpushed, l.map(|i| i.unpushed), &STYLE.ahead_behind)
    }

    {
        "tag:n", "{_tag:n_}", "Tag on the current commit, or `untagged`.",

        |s, _c| s.tag.clone(),
        |s, _c, l| {
            let style = if s.has_tag { &STYLE.upstream } else { &STYLE.missing };
            apply_style(s.tag_text(), l.map(|i| i.tag), Some(style))
        }
    }

    {
        "release", "{_release_}", "Latest tag in the history of the current branch, or `untagged`.",

        |s, _c| s.release.clone(),
        |s, _c, l| {
            let style = if s.has_release { &STYLE.upstream } else { &STYLE.missing };
            apply_style(s.release_text(), l.map(|i| i.release), Some(style))
        }
    }

    {
        "unreleased", "{_unreleased_}", "Commits after that tag (empty if there is none).",

        |s, _c| s.unreleased.clone(),
        |s, _c, l| apply_optional(&s.unreleased, l.map(|i| i.unreleased), &STYLE.ahead_behind)
    }

    {
        "state", "{_state_}", "In-progress operation: merge, rebase, cherry-pick, revert, bisect or mailbox.",

        |s, _c| s.repo_state.clone(),
        |s, _c, l| apply_style(&s.repo_state, l.map(|i| i.repo_state), Some(&STYLE.repo_state))
    }

    {
        "shallow", "{_shallow_}", "Marker for shallow clones.",

        |s, _c| s.shallow_marker().to_string(),
        |s, _c, l| apply_style(s.shallow_marker(), l.map(|i| i.shallow), Some(&STYLE.repo_state))
    }

    {
        "remote:c", "{_remote:c_}", "Total number of remotes.",

        |s, _c| s.remote_count.to_string(),
        |s, _c, l| apply_style(&s.remote_count.to_string(), l.map(|i| i.remote_count), Some(&STYLE.count))
    }

    {
        "tag:c", "{_tag:c_}", "Total number of tags.",

        |s, _c| s.tag_count.to_string(),
        |s, _c, l| apply_style(&s.tag_count.to_string(), l.map(|i| i.tag_count), Some(&STYLE.count))
    }

    {
        "worktree:c", "{_worktree:c_}", "Number of linked worktrees.",

        |s, _c| s.worktree_count.to_string(),
        |s, _c, l| apply_style(&s.worktree_count.to_string(), l.map(|i| i.worktree_count), Some(&STYLE.count))
    }

    {
        "stash:c", "{_stash:c_}", "Number of stash entries.",

        |s, _c| s.stash_count.to_string(),
        |s, _c, l| apply_style(&s.stash_count.to_string(), l.map(|i| i.stash_count), Some(&STYLE.count))
    }

    {
        "user:n", "{_user:n_}", "Configured git user.name.",

        |s, _c| s.user_name.clone(),
        |s, _c, l| apply_optional(&s.user_name, l.map(|i| i.user_name), &STYLE.user)
    }

    {
        "user:e", "{_user:e_}", "Configured git user.email.",

        |s, _c| s.user_email.clone(),
        |s, _c, l| apply_optional(&s.user_email, l.map(|i| i.user_email), &STYLE.user)
    }

    {
        "commit:s", "{_commit:s_}", "Summary (first line) of the latest commit.",

        |s, _c| s.commit_summary.clone(),
        |s, _c, l| apply_optional(&s.commit_summary, l.map(|i| i.commit_summary), &STYLE.summary)
    }
}
