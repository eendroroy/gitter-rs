//! Checks that a version is ready to be tagged. Tagging and pushing are left to a person.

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
        let changelog = "## [0.5.0] - 2027-01-02\n\n[Unreleased]: https://example.com/0.5.0...development\n[0.5.0]: https://example.com/0.4.0...0.5.0\n";
        let bug_report = "      placeholder: gitter 0.5.0\n";
        assert!(problems_in_files("0.5.0", manifest, changelog, bug_report).is_empty());
        assert_eq!(problems_in_files("0.6.0", manifest, changelog, bug_report).len(), 5);
    }
}
