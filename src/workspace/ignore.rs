use crate::style::reason;
use ignore::Match;
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use std::fmt::Display;
use std::path::Path;

/// The rules of a `.gitterignore` file, or `None` if there is no such file in `directory`. If it
/// cannot be used, returns the reason: commands could otherwise run where they must not.
pub fn ignore_rules(directory: &Path, name: &str) -> Result<Option<Gitignore>, String> {
    let file = directory.join(name);
    if !file.exists() {
        return Ok(None);
    }
    let bytes = std::fs::read(&file)
        .map_err(|e| format!("cannot read {}: {}", file.display(), reason(&e)))?;
    let text = String::from_utf8_lossy(&bytes);
    let mut rules = GitignoreBuilder::new(directory);
    for (index, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        rules
            .add_line(None, &literal_braces(&without_dot(line)))
            .map_err(|e| invalid(&file, Some(index + 1), &e))?;
    }
    rules.build().map(Some).map_err(|e| invalid(&file, None, &e))
}

/// Paths are shown with `./` in front. Git has no such patterns, so here they mean the same as `/`.
fn without_dot(line: &str) -> String {
    match (line.strip_prefix("./"), line.strip_prefix("!./")) {
        (Some(path), _) => format!("/{path}"),
        (_, Some(path)) => format!("!/{path}"),
        _ => line.to_string(),
    }
}

/// For Git, braces are ordinary characters, but the library reads `{a,b}` as alternatives.
fn literal_braces(line: &str) -> String {
    let mut result = String::with_capacity(line.len());
    let mut is_escaped = false;
    for c in line.chars() {
        if ['{', '}'].contains(&c) && !is_escaped {
            result.push('\\');
        }
        is_escaped = c == '\\' && !is_escaped;
        result.push(c);
    }
    result
}

fn invalid(file: &Path, line: Option<usize>, error: &dyn Display) -> String {
    let line = line.map(|line| format!(", line {line}")).unwrap_or_default();
    format!("invalid pattern in {}{line}: {error}", file.display())
}

/// Whether the directory is ignored. As in Git, the last pattern that matches counts, and a file
/// further down comes before those above it. `rules` has the files from the top to the bottom.
pub fn is_ignored<'a>(
    directory: &Path,
    rules: impl DoubleEndedIterator<Item = &'a Gitignore>,
) -> bool {
    for rules in rules.rev() {
        match rules.matched(directory, true) {
            Match::Ignore(_) => return true,
            Match::Whitelist(_) => return false,
            Match::None => {}
        }
    }
    false
}
