use crate::address::without_password;
use serde::{Deserialize, Serialize};
use std::path::{Component, Path};

/// The newest version that can be read. Files get the oldest one that has all they need, so that
/// older versions of gitter can read them too: 2 is only for labels and 3 for `clone`, which those
/// before would lose.
pub const META_VERSION: u32 = 3;

/// How `sync` makes a clone smaller. Only these words, as options of git could run programs.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CloneKind {
    /// Without the contents of old files.
    Blobless,
    /// Only the last commit of each branch.
    Shallow,
}

/// A repository recorded in the metafile. `path` is the repository directory
/// relative to the workspace, using `/` separators and no leading `./`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(from = "RawMetadata")]
pub struct Metadata {
    pub path: String,
    pub url: String,
    pub branch: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<String>,
    #[serde(rename = "clone")]
    pub clone_kind: Option<CloneKind>,
}

/// Also reads the pre-versioned layout where `path` was the parent directory and `name` the leaf.
#[derive(Deserialize)]
struct RawMetadata {
    path: String,
    #[serde(default)]
    name: Option<String>,
    url: String,
    #[serde(default)]
    branch: Option<String>,
    #[serde(default)]
    labels: Vec<String>,
    #[serde(default)]
    clone: Option<CloneKind>,
}

impl From<RawMetadata> for Metadata {
    fn from(raw: RawMetadata) -> Self {
        let path = match raw.name {
            Some(name) => normalize_path(&format!("{}/{}", raw.path, name)),
            None => normalize_path(&raw.path),
        };
        Metadata {
            path,
            url: raw.url,
            branch: raw.branch,
            labels: raw.labels,
            clone_kind: raw.clone,
        }
    }
}

impl Metadata {
    /// Without a password, as the metafile is there to be shared.
    pub fn new(path: &str, url: &str, branch: Option<String>) -> Self {
        Metadata {
            path: normalize_path(path),
            url: without_password(url),
            branch,
            labels: Vec::new(),
            clone_kind: None,
        }
    }

    /// Rejects entries that would leave the workspace, be read by git as options, or control the
    /// terminal. The messages show control characters as text.
    pub fn validate(&self) -> Result<(), String> {
        let url = self.shown_url();
        let branch = self.branch.as_deref().unwrap_or_default();
        // What is checked, and how the message shows it.
        let texts = [
            ("path", self.path.as_str(), self.path.as_str()),
            ("url", &self.url, &url),
            ("branch", branch, branch),
        ];
        for (name, text, shown) in texts {
            if text.contains(char::is_control) {
                return Err(format!("{name} {shown:?} must not have control characters"));
            }
        }
        let inside = Path::new(&self.path).components().all(|c| matches!(c, Component::Normal(_)));
        if self.path.is_empty() || !inside {
            return Err(format!("path {:?} must stay inside the workspace", self.path));
        }
        if self.path.split('/').any(is_dot_git) {
            return Err(format!("path {:?} must not contain a .git directory", self.path));
        }
        if self.url.starts_with('-') {
            return Err(format!("url {url:?} must not start with '-'"));
        }
        if self.branch.as_deref().is_some_and(|b| b.starts_with('-')) {
            return Err(format!("branch of {:?} must not start with '-'", self.path));
        }
        if let Some(label) = self.labels.iter().find(|label| !is_label(label)) {
            return Err(format!(
                "label {label:?} of {:?} must have only letters, digits and any of `-_./`, and start \
                 with a letter or digit",
                self.path
            ));
        }
        Ok(())
    }

    /// The address for all output. One that somebody wrote into the metafile can have a password.
    pub fn shown_url(&self) -> String {
        without_password(&self.url)
    }

    /// The labels as people and commands get them.
    pub fn labels_text(&self) -> String {
        self.labels.join(",")
    }

    pub fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaFile {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub repos: Vec<Metadata>,
}

impl MetaFile {
    /// The oldest version that has all that is recorded here.
    pub fn needed_version(&self) -> u32 {
        if self.repos.iter().any(|repo| repo.clone_kind.is_some()) {
            3
        } else if self.repos.iter().any(|repo| !repo.labels.is_empty()) {
            2
        } else {
            1
        }
    }
}

fn default_version() -> u32 {
    1
}

/// So that a label needs no quotes in a filter, and a list of them is clear.
fn is_label(label: &str) -> bool {
    label.starts_with(char::is_alphanumeric)
        && label.chars().all(|c| c.is_alphanumeric() || "-_./".contains(c))
}

impl Default for MetaFile {
    fn default() -> Self {
        MetaFile {
            version: default_version(),
            repos: vec![],
        }
    }
}

/// Whether a file system may take `name` for `.git`: Windows ignores trailing dots and spaces and
/// anything after a `:`, and has the short name `git~1`; HFS+ ignores some invisible characters.
fn is_dot_git(name: &str) -> bool {
    let visible: String = name
        .chars()
        .take_while(|&c| c != ':')
        .filter(|c| {
            !matches!(c, '\u{200c}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{206a}'..='\u{206f}' | '\u{feff}')
        })
        .collect();
    let name = visible.trim_end_matches(['.', ' ']);
    name.eq_ignore_ascii_case(".git") || name.eq_ignore_ascii_case("git~1")
}

pub fn normalize_path(path: &str) -> String {
    path.split(['/', '\\'])
        .filter(|part| !part.is_empty() && *part != ".")
        .collect::<Vec<_>>()
        .join("/")
}

/// Compares remote urls ignoring a trailing `/` and `.git`, and passwords, which are not recorded.
pub fn same_url(a: &str, b: &str) -> bool {
    let clean =
        |s: &str| without_password(s).trim_end_matches('/').trim_end_matches(".git").to_string();
    clean(a) == clean(b)
}
