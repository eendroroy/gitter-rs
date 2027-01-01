//! The details of a repository as people see them: without passwords and control characters.

use crate::address::without_password;
use crate::repository::properties::Properties;
use crate::style::one_line;
use std::path::Path;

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
}
