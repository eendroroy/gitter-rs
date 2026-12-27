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
            r"^\.local/repo_00 on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_02 on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_bare_00 bare on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/ign_10/repo_11 on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
        }
        stderr: {}
    );
}

#[test]
fn filter_boolean_precedence_grouping_and_negation() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "name:repo_00 || name:repo_02 && branch:feature/feature-3" }
        stdout: {
            r"^\.local/repo_00 on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$"
        }
        stderr: {}
    );
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "(name:repo_00 || name:repo_02) && ! branch:feature/feature-3" }
        stdout: {
            r"^\.local/repo_00 on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_02 on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$"
        }
        stderr: {}
    );
}

#[test]
fn filter_path_name_and_suffix_patterns() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "path:.local/ign_10/" }
        stdout: {
            r"^\.local/ign_10/repo_11 on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$"
        }
        stderr: {}
    );
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "name:+00" }
        stdout: {
            r"^\.local/repo_00 on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_bare_00 bare on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$"
        }
        stderr: {}
    );
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "name:+bare+" }
        stdout: {
            r"^\.local/repo_bare_00 bare on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_bare_06 bare on detached \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$"
        }
        stderr: {}
    );
}

#[test]
fn filter_bare_and_active_greater_than_conditions() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "bare:" }
        stdout: {
            r"^\.local/repo_bare_00 bare on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_bare_06 bare on detached \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$"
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
            r"^\.local/repo_00 on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_02 on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_03 on feature/feature-3 \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_04 on feature/feature-4 \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_05 on feature/feature-5 \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_06 on detached \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_bare_00 bare on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_bare_06 bare on detached \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/ign_10/repo_11 on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
        }
        stderr: { "^warning: repo_07 has no commits, so its age is unknown$" }
    );
}

#[test]
fn filter_selects_commits_younger_than_one_month() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "active:<1mo && path:.local+" }
        stdout: {
            r"^\.local/repo_00 on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_02 on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_03 on feature/feature-3 \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_04 on feature/feature-4 \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_05 on feature/feature-5 \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_06 on detached \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_bare_00 bare on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_bare_06 bare on detached \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/ign_10/repo_11 on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
        }
        stderr: { "^warning: repo_07 has no commits, so its age is unknown$" }
    );
}

#[test]
fn filter_selects_commits_younger_than_two_days() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "active:<2d && path:.local+" }
        stdout: {
            r"^\.local/repo_00 on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_bare_00 bare on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
        }
        stderr: { "^warning: repo_07 has no commits, so its age is unknown$" }
    );
}

#[test]
fn filter_selects_commits_younger_than_forty_eight_hours() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "active:<48h && path:.local+" }
        stdout: {
            r"^\.local/repo_00 on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
            r"^\.local/repo_bare_00 bare on master \[[0-9a-f]*\] by indrajit \d+ (s|mi|h|d|mo|y)$",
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
