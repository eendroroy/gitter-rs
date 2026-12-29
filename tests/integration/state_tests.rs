//! Operations of Git that were started and wait for someone to finish them.
#![cfg(unix)]

use crate::support::{git_command, gitter_command, init, stdout, temp_dir};
use std::fs;
use std::path::Path;

/// Returns whether it succeeded, as most of these operations stop at a conflict.
fn git(dir: &Path, args: &[&str]) -> bool {
    git_command(dir).args(args).output().unwrap().status.success()
}

fn commit(dir: &Path, text: &str) {
    fs::write(dir.join("file"), text).unwrap();
    assert!(git(dir, &["add", "file"]) && git(dir, &["commit", "-q", "-m", text]));
}

#[test]
fn every_operation_in_progress_has_a_name() {
    let root = temp_dir("state");
    let repo = root.join("repo");
    init(&repo);
    commit(&repo, "one");
    assert!(git(&repo, &["switch", "-q", "-c", "side"]));
    commit(&repo, "side");
    assert!(git(&repo, &["format-patch", "-q", "-1", "-o", ".."]));
    assert!(git(&repo, &["switch", "-q", "main"]));
    commit(&repo, "two");
    commit(&repo, "three");

    let state = |filter: &str| {
        let args = ["ls", "-t", "{_state_}", "-f", filter];
        stdout(gitter_command(&root).args(args)).trim().to_string()
    };
    assert_eq!(state("state:"), "");
    for (start, stops, end, expected) in [
        (&["merge", "side"][..], true, &["merge", "--abort"][..], "merge"),
        (&["rebase", "side"], true, &["rebase", "--abort"], "rebase"),
        (&["cherry-pick", "side"], true, &["cherry-pick", "--abort"], "cherry-pick"),
        (&["revert", "--no-edit", "HEAD~1"], true, &["revert", "--abort"], "revert"),
        (&["bisect", "start"], false, &["bisect", "reset"], "bisect"),
        (&["am", "../0001-side.patch"], true, &["am", "--abort"], "mailbox"),
    ] {
        assert_eq!(git(&repo, start), !stops, "{start:?}");
        assert_eq!(state("state:"), expected, "{start:?}");
        assert_eq!(state(&format!("state:{expected}")), expected);
        assert!(git(&repo, end), "{end:?}");
        assert_eq!(state("state:"), "", "{end:?}");
    }
    fs::remove_dir_all(root).unwrap();
}
