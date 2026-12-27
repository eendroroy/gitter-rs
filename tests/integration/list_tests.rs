#[test]
fn list_displays_repository_details() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "path:.local+" }
        stdout: {
            r"^\.local/repo_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_02  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_03  feature/feature-3  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_04  feature/feature-4  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_05  feature/feature-5  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_06  detached  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_07  no commits  -  -  -$",
            r"^\.local/repo_bare_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit  bare$",
            r"^\.local/repo_bare_06  detached  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit  bare$",
            r"^\.local/ign_10/repo_11  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
        }
        stderr: { }
    );
}
#[test]
fn list_aligns_repository_details() {
    gitter_test!(
        args: { "list", "-d", "3", "-f", "path:.local+" }
        stdout: {
            r"^\.local/repo_00         master             [0-9a-f]{8}  [ \d]\d h  indrajit$",
            r"^\.local/repo_02         master             [0-9a-f]{8}  [ \d]\d d  indrajit$",
            r"^\.local/repo_03         feature/feature-3  [0-9a-f]{8}  [ \d]\d d  indrajit$",
            r"^\.local/repo_04         feature/feature-4  [0-9a-f]{8}  [ \d]\d d  indrajit$",
            r"^\.local/repo_05         feature/feature-5  [0-9a-f]{8}  [ \d]\d d  indrajit$",
            r"^\.local/repo_06         detached           [0-9a-f]{8}  [ \d]\d d  indrajit$",
            r"^\.local/repo_07         no commits         -            -  -$",
            r"^\.local/repo_bare_00    master             [0-9a-f]{8}  [ \d]\d h  indrajit  bare$",
            r"^\.local/repo_bare_06    detached           [0-9a-f]{8}  [ \d]\d d  indrajit  bare$",
            r"^\.local/ign_10/repo_11  master             [0-9a-f]{8}  [ \d]\d d  indrajit$",
        }
        stderr: { }
    );
}

#[test]
fn list_filters_repositories_by_branch() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-f", "branch:master && path:.local+" }
        stdout: {
            r"^\.local/repo_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_02  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_bare_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit  bare$",
            r"^\.local/ign_10/repo_11  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
        }
        stderr: { }
    );
}

#[test]
fn list_sorts_repositories_by_template() {
    gitter_test!(
        args: { "list", "-d", "3", "-a", "never", "-s", "{_branch:n_}{_name_}", "-f", "path:.local+" }
        stdout: {
            r"^\.local/repo_06  detached  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_07  no commits  -  -  -$",
            r"^\.local/repo_bare_06  detached  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit  bare$",
            r"^\.local/repo_03  feature/feature-3  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_04  feature/feature-4  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_05  feature/feature-5  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_02  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/ign_10/repo_11  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit$",
            r"^\.local/repo_bare_00  master  [0-9a-f]{8}  \d+ (s|mi|h|d|mo|y)  indrajit  bare$",
        }
        stderr: { }
    );
}
