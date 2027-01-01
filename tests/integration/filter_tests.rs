use crate::support::{git, gitter_command, init, outcome, temp_dir};
use std::fs;

#[test]
fn filter_rejects_invalid_active_durations() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "active:<48 && path:.local+" }
        stdout: { }
        stderr: { "^error: invalid filter: `active:<48` has an invalid value$", r"^  tip: see `gitter help filters`$" }
    );
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "active:<48x && path:.local+" }
        stdout: { }
        stderr: { "^error: invalid filter: `active:<48x` has an invalid value$", r"^  tip: see `gitter help filters`$" }
    );
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "active:-48h && path:.local+" }
        stdout: { }
        stderr: { "^error: invalid filter: `active:-48h` has an invalid value$", r"^  tip: see `gitter help filters`$" }
    );
}

#[test]
fn filter_selects_repositories_by_branch() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "branch:master && path:.local+" }
        stdout: {
            r"^\./\.local/repo_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_02  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_bare_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/ign_10/repo_11  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
        }
        stderr: {}
    );
}

#[test]
fn filter_boolean_precedence_grouping_and_negation() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "name:repo_00 || name:repo_02 && branch:feature/feature-3" }
        stdout: {
            r"^\./\.local/repo_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$"
        }
        stderr: {}
    );
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "(name:repo_00 || name:repo_02) && ! branch:feature/feature-3" }
        stdout: {
            r"^\./\.local/repo_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_02  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$"
        }
        stderr: {}
    );
}

#[test]
fn filter_path_name_and_suffix_patterns() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "path:.local/ign_10/" }
        stdout: {
            r"^\./\.local/ign_10/repo_11  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$"
        }
        stderr: {}
    );
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "name:+00" }
        stdout: {
            r"^\./\.local/repo_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_bare_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$"
        }
        stderr: {}
    );
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "name:+bare+" }
        stdout: {
            r"^\./\.local/repo_bare_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_bare_06  detached  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$"
        }
        stderr: {}
    );
}

#[test]
fn filter_bare_and_active_greater_than_conditions() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "bare:" }
        stdout: {
            r"^\./\.local/repo_bare_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_bare_06  detached  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$"
        }
        stderr: {}
    );
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "active:>100y" }
        stdout: {}
        stderr: { "^warning: repo_07 has no commits, so its age is unknown$", r"^No repositories match the filter \(\d+ found\)\.$" }
    );
}

#[test]
fn filter_rejects_malformed_boolean_expressions() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "name:repo_00 &&" }
        stdout: {}
        stderr: { "^error: invalid filter: expected a clause such as `name:api` at the end$", r"^  tip: see `gitter help filters`$" }
    );
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "(name:repo_00 || name:repo_02" }
        stdout: {}
        stderr: { r"^error: invalid filter: expected `\)` at the end$", r"^  tip: see `gitter help filters`$" }
    );
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "unknown:repo_00" }
        stdout: {}
        stderr: { "^error: invalid filter: unknown prefix `unknown:`$", r"^  tip: see `gitter help filters`$" }
    );
}

#[test]
fn filter_selects_commits_younger_than_one_year() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "active:<1y && path:.local+" }
        stdout: {
            r"^\./\.local/repo_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_02  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_03  feature/feature-3  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_04  feature/feature-4  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_05  feature/feature-5  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_06  detached  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_bare_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_bare_06  detached  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/ign_10/repo_11  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
        }
        stderr: { "^warning: repo_07 has no commits, so its age is unknown$" }
    );
}

#[test]
fn filter_selects_commits_younger_than_one_month() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "active:<1mo && path:.local+" }
        stdout: {
            r"^\./\.local/repo_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_02  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_03  feature/feature-3  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_04  feature/feature-4  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_05  feature/feature-5  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_06  detached  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_bare_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_bare_06  detached  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/ign_10/repo_11  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
        }
        stderr: { "^warning: repo_07 has no commits, so its age is unknown$" }
    );
}

#[test]
fn filter_selects_commits_younger_than_two_days() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "active:<2d && path:.local+" }
        stdout: {
            r"^\./\.local/repo_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_bare_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
        }
        stderr: { "^warning: repo_07 has no commits, so its age is unknown$" }
    );
}

#[test]
fn filter_selects_commits_younger_than_forty_eight_hours() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "active:<48h && path:.local+" }
        stdout: {
            r"^\./\.local/repo_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\./\.local/repo_bare_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
        }
        stderr: { "^warning: repo_07 has no commits, so its age is unknown$" }
    );
}

#[test]
fn filter_fields_are_computed_even_when_template_does_not_use_them() {
    gitter_test!(
        args: {
            "list",
            "--filter", "name:repo_bare_06 & bare: & branch:detached & active:>1d",
            "--info-template", "{_name_}\\s{_size_}",
        }
        stdout: { r"^repo_bare_06 \d+K\s*$" }
        stderr: { }
    );
}

#[test]
fn filter_that_matches_nothing_says_so() {
    gitter_test!(
        args: {
            "list",
            "--filter", "name:repo_bare_06 & !bare:",
            "--info-template", "{_name_}\\s{_size_}",
        }
        stdout: { }
        stderr: { r"^No repositories match the filter \(\d+ found\)\.$" }
    );
}

#[test]
fn filter_has_selects_repositories_with_a_file_or_directory() {
    let root = temp_dir("filter-has");
    let (one, two) = (root.join("one"), root.join("two"));
    for repo in [&one, &two] {
        init(repo);
    }
    git(&root, &["clone", "-q", "--bare", "one", "bare.git"]);
    fs::create_dir_all(one.join(".github/workflows")).unwrap();
    // One that Git ignores counts too.
    fs::write(one.join(".gitignore"), "Cargo.toml").unwrap();
    fs::write(one.join("Cargo.toml"), "").unwrap();
    fs::write(two.join("c++"), "").unwrap();
    // The current directory is not one of the repositories.
    fs::write(root.join("outside"), "").unwrap();

    let list = |filter: &str| {
        let args = ["ls", "-a", "never", "-t", "{_name_}", "-f", filter];
        let (status, out, err) = outcome(gitter_command(&root).args(args));
        (status, out.replace('\n', " "), err)
    };
    for (filter, expected) in [
        ("has:Cargo.toml", "one "),
        ("has:./Cargo.toml", "one "),
        ("has:.github", "one "),
        ("has:.github/workflows", "one "),
        ("has:workflows", ""),
        ("has:outside", ""),
        ("has:'c++'", "two "),
        ("has:\"c++\" || has:Cargo.toml", "one two "),
        ("!has:Cargo.toml", "bare.git two "),
        ("!has:Cargo.toml && !bare:", "two "),
        // A bare repository has this file, but not in a working tree.
        ("has:HEAD", ""),
    ] {
        let (status, out, err) = list(filter);
        assert_eq!((status, out.as_str()), (0, expected), "{filter} {err}");
    }

    for value in ["", ".", "+.toml", "Cargo+", "../two", "a/../../two", "/etc"] {
        let (status, out, err) = list(&format!("has:{value}"));
        assert_eq!((status, out.as_str()), (2, ""), "{value}");
        let problem = format!(
            "error: invalid filter: `has:{value}` needs a path in the repository, as in `has:Cargo.toml`"
        );
        assert!(err.starts_with(&problem), "{err}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn filter_has_counts_a_link_without_its_target() {
    let root = temp_dir("filter-has-link");
    init(&root.join("one"));
    std::os::unix::fs::symlink("missing", root.join("one/link")).unwrap();
    let (_, out, _) =
        outcome(gitter_command(&root).args(["ls", "-t", "{_name_}", "-f", "has:link"]));
    assert_eq!(out, "one\n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn filter_has_does_not_match_what_is_not_cloned() {
    let root = temp_dir("filter-has-missing");
    fs::write(root.join("here"), "").unwrap();
    let meta =
        "version = 1\n\n[[repos]]\npath = \"gone\"\nurl = \"https://example.com/gone.git\"\n";
    fs::write(root.join(".gitter.meta.toml"), meta).unwrap();
    let list = |filter: &str| outcome(gitter_command(&root).args(["meta", "list", "-f", filter])).1;
    // The file is in the current directory, not in the repository.
    assert_eq!(list("has:here"), "");
    assert!(list("!has:here").starts_with("./gone"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn filter_has_looks_in_each_linked_worktree() {
    let root = temp_dir("filter-has-worktree");
    let main = root.join("main");
    init(&main);
    git(&main, &["commit", "-q", "--allow-empty", "-m", "one"]);
    git(&main, &["worktree", "add", "-q", "../linked"]);
    fs::write(root.join("linked/only-here"), "").unwrap();
    let args = ["ls", "--worktrees", "-t", "{_name_}", "-f", "has:only-here"];
    assert_eq!(outcome(gitter_command(&root).args(args)).1, "linked\n");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn filter_refuses_a_value_that_it_would_ignore() {
    let root = temp_dir("filter-no-value");
    init(&root.join("one"));
    fs::write(root.join("one/new"), "").unwrap();
    for name in ["bare", "default", "dirty", "shallow"] {
        for filter in
            [format!("{name}:no"), format!("!{name}:no"), format!("name:one || {name}:x+")]
        {
            let (status, out, err) = outcome(gitter_command(&root).args(["ls", "-f", &filter]));
            assert_eq!((status, out.as_str()), (2, ""), "{filter}");
            assert!(err.contains("has an invalid value"), "{filter}: {err}");
        }
    }
    let args = ["ls", "-f", "dirty: && !bare:", "-t", "{_name_}"];
    assert_eq!(outcome(gitter_command(&root).args(args)).1, "one\n");
    fs::remove_dir_all(root).unwrap();
}
