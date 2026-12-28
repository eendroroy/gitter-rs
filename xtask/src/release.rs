//! Checks that a version is ready to be tagged, and writes the notes for its release page. Tagging
//! and pushing are left to a person.

use crate::{Result, cannot, cargo, check as check_code, output, root};
use std::fs;

const BUG_REPORT: &str = ".github/ISSUE_TEMPLATE/bug_report.yml";

pub fn check(version: &str) -> Result {
    if !is_version(version) {
        return Err(format!(
            "`{version}` is not a version such as 0.5.0\n  tip: tags have no `v` in front"
        ));
    }

    let mut problems = Vec::new();
    match output("git", &["status", "--porcelain"]) {
        Some(changes) if changes.is_empty() => {}
        Some(_) => problems.push("there are uncommitted changes".to_string()),
        None => return Err("cannot run `git status`".into()),
    }
    if output("git", &["tag", "--list", version]).is_some_and(|tag| !tag.is_empty()) {
        problems.push(format!("the tag {version} exists already"));
    } else {
        let tag = format!("refs/tags/{version}");
        match output("git", &["ls-remote", "origin", &tag]) {
            Some(tag) if tag.is_empty() => {}
            Some(_) => problems.push(format!("the tag {version} exists already on origin")),
            None => problems.push("cannot ask origin whether the tag exists".into()),
        }
    }
    problems.extend(problems_in_files(
        version,
        &read("Cargo.toml")?,
        &read("CHANGELOG.md")?,
        &read(BUG_REPORT)?,
    ));
    if !problems.is_empty() {
        return Err(format!("{version} is not ready:\n  - {}", problems.join("\n  - ")));
    }

    check_code()?;
    cargo(&["package", "--package", "gitter-rs"], &[])?;

    println!(
        "\n{version} is ready. To release the current commit, run:\n\n  \
         git tag {version}\n  git push origin {version}\n\n\
         GitHub then builds the downloads and publishes the release."
    );
    Ok(())
}

/// Prints the notes for `version`. The release workflow puts them on the release page.
pub fn print_notes(version: &str) -> Result {
    println!("{}", notes(version, &read("CHANGELOG.md")?)?);
    Ok(())
}

/// The part of the changelog about `version`, and a link to all its changes. A pre-release has no
/// part of its own, so it gets the unreleased changes.
fn notes(version: &str, changelog: &str) -> Result<String> {
    let part = match version {
        _ if is_version(version) => version,
        _ if is_pre_release(version) => "Unreleased",
        _ => return Err(format!("`{version}` is not a version such as 0.5.0 or 0.5.0.rc.1")),
    };

    let heading = format!("## [{part}]");
    let mut lines = changelog.lines().skip_while(|line| !line.starts_with(&heading));
    lines.next().ok_or_else(|| format!("CHANGELOG.md has no part `{heading}`"))?;
    // The last part ends at the links.
    let is_end = |line: &&str| line.starts_with("## ") || line.starts_with("[Unreleased]: ");
    let text = lines.take_while(|line| !is_end(line)).collect::<Vec<_>>().join("\n");
    let text = text.trim();
    if text.is_empty() {
        return Err(format!("the part `{heading}` of CHANGELOG.md is empty"));
    }

    let link = format!("[{part}]: ");
    let (repository, range) = changelog
        .lines()
        .find_map(|line| line.strip_prefix(&link)?.split_once("/compare/"))
        .ok_or_else(|| format!("CHANGELOG.md has no link that compares [{part}] at the end"))?;
    // The link for the unreleased changes ends in a branch, which goes on after the release.
    let from = range.split("...").next().unwrap_or(range);

    // A link to a file of the repository does not work on the release page.
    let mut pieces = text.split("](");
    let mut text = pieces.next().unwrap_or_default().to_string();
    for piece in pieces {
        text += "](";
        if !piece.starts_with("http") {
            text += &format!("{repository}/blob/{version}/");
        }
        text += piece;
    }
    Ok(format!("{text}\n\n**Full Changelog**: {repository}/compare/{from}...{version}"))
}

/// Whether the release workflow would take `version` as a tag for a pre-release: `0.5.0.rc.1`.
fn is_pre_release(version: &str) -> bool {
    let parts: Vec<_> = version.splitn(4, '.').collect();
    let is_number = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    parts.len() == 4
        && is_version(&parts[..3].join("."))
        && parts[3]
            .split_once('.')
            .is_some_and(|(kind, number)| ["a", "b", "rc"].contains(&kind) && is_number(number))
}

/// Whether the release workflow would take `version` as a tag: three numbers.
fn is_version(version: &str) -> bool {
    let is_number = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    version.split('.').count() == 3 && version.split('.').all(is_number)
}

fn read(file: &str) -> Result<String> {
    let path = root().join(file);
    fs::read_to_string(&path).map_err(|e| cannot("read", &path, e))
}

/// The places that name the version and must change with every release.
fn problems_in_files(
    version: &str,
    manifest: &str,
    changelog: &str,
    bug_report: &str,
) -> Vec<String> {
    let mut problems = Vec::new();
    // The first one is that of the package; those of dependencies come later.
    let current = manifest
        .lines()
        .find_map(|line| line.strip_prefix("version = \"")?.strip_suffix('"'))
        .unwrap_or("none");
    if current != version {
        problems.push(format!("the version in Cargo.toml is {current}"));
    }

    let has_line = |start: &str| changelog.lines().any(|line| line.starts_with(start));
    if !has_line(&format!("## [{version}] - ")) {
        problems.push(format!("CHANGELOG.md has no part `## [{version}] - <DATE>`"));
    } else if let Err(problem) = notes(version, changelog) {
        problems.push(format!("there are no notes for the release page: {problem}"));
    }
    if !has_line(&format!("[{version}]: ")) {
        problems.push(format!("CHANGELOG.md has no link for [{version}] at the end"));
    }
    let compares =
        |line: &str| line.starts_with("[Unreleased]: ") && line.contains(&format!("/{version}..."));
    if !changelog.lines().any(compares) {
        problems.push(format!("the link for [Unreleased] in CHANGELOG.md is not from {version}"));
    }

    if !bug_report.lines().any(|line| line.ends_with(&format!(" gitter {version}"))) {
        problems.push(format!("the example in {BUG_REPORT} is not `gitter {version}`"));
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_what_the_workflow_builds() {
        assert!(is_version("0.5.0"));
        assert!(is_version("12.33.9"));
        for wrong in ["v0.5.0", "0.5", "0.5.0-rc.1", "0..1", ""] {
            assert!(!is_version(wrong), "{wrong}");
        }
    }

    #[test]
    fn finds_every_place_with_another_version() {
        let manifest = "[package]\nversion = \"0.5.0\"\n\n[dependencies]\nversion = \"9.9.9\"\n";
        let changelog = "## [0.5.0] - 2027-01-02\n\nFaster.\n\n[Unreleased]: https://example.com/compare/0.5.0...development\n[0.5.0]: https://example.com/compare/0.4.0...0.5.0\n";
        let bug_report = "      placeholder: gitter 0.5.0\n";
        assert!(problems_in_files("0.5.0", manifest, changelog, bug_report).is_empty());
        assert_eq!(problems_in_files("0.6.0", manifest, changelog, bug_report).len(), 5);
        let empty = changelog.replace("Faster.", "");
        assert_eq!(problems_in_files("0.5.0", manifest, &empty, bug_report).len(), 1);
    }

    #[test]
    fn notes_are_the_part_of_the_version() {
        let changelog = "\
# Changelog

## [Unreleased]

Soon.

## [0.5.0] - 2027-01-02

See the [guide](USAGE.md) and [this](https://example.org).

### New

- A thing.

## [0.4.0] - 2027-01-01

- Older.

[Unreleased]: https://example.com/r/compare/0.5.0...development
[0.5.0]: https://example.com/r/compare/0.4.0...0.5.0
[0.4.0]: https://example.com/r/compare/0.3.0...0.4.0
";
        let expected = "\
See the [guide](https://example.com/r/blob/0.5.0/USAGE.md) and [this](https://example.org).

### New

- A thing.

**Full Changelog**: https://example.com/r/compare/0.4.0...0.5.0";
        assert_eq!(notes("0.5.0", changelog).unwrap(), expected);
        // The last part, without the links below it.
        let last = "- Older.\n\n**Full Changelog**: https://example.com/r/compare/0.3.0...0.4.0";
        assert_eq!(notes("0.4.0", changelog).unwrap(), last);
        let soon = "Soon.\n\n**Full Changelog**: https://example.com/r/compare/0.5.0...0.6.0.rc.1";
        assert_eq!(notes("0.6.0.rc.1", changelog).unwrap(), soon);

        for wrong in ["0.6.0", "v0.5.0", "0.5.0-rc.1", "0.5.0.rc", "0.5.0.x.1", "Unreleased", ""] {
            assert!(notes(wrong, changelog).is_err(), "{wrong}");
        }
        assert!(notes("0.5.0", "## [0.5.0]\n\n## [0.4.0]\n").is_err());
    }
}
