use crate::print_error;
use crate::style::reason;
use ignore::Match;
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use std::fmt::Display;
use std::path::Path;

/// The rules of a `.gitterignore` file, or `None` if there is no such file in `directory`. Exits
/// with a message if it cannot be used, as commands could then run where they must not.
pub fn ignore_rules(directory: &Path, name: &str) -> Option<Gitignore> {
    let file = directory.join(name);
    if !file.exists() {
        return None;
    }
    let bytes = std::fs::read(&file).unwrap_or_else(|e| {
        print_error!("cannot read {}: {}", file.display(), reason(&e));
        std::process::exit(1);
    });
    let text = String::from_utf8_lossy(&bytes);
    let mut rules = GitignoreBuilder::new(directory);
    for (index, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        if let Err(e) = rules.add_line(None, &literal_braces(&without_dot(line))) {
            invalid(&file, Some(index + 1), &e);
        }
    }
    Some(rules.build().unwrap_or_else(|e| invalid(&file, None, &e)))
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

fn invalid(file: &Path, line: Option<usize>, error: &dyn Display) -> ! {
    let line = line.map(|line| format!(", line {line}")).unwrap_or_default();
    print_error!("invalid pattern in {}{line}: {error}", file.display());
    std::process::exit(1);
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
