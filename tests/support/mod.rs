//! What the integration tests share: directories of their own, and running `git` and `gitter`.

use crate::GIT_TEST_ENV;
use std::fmt::Debug;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The program that is tested.
pub const GITTER: &str = env!("CARGO_BIN_EXE_gitter");

/// Exit code, stdout and stderr.
pub type Outcome = (i32, String, String);

/// An empty directory for one test, whose `name` no other test uses.
pub fn temp_dir(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("gitter-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

/// `git` in `dir`, with the same settings on every machine. These also win over the user that a
/// repository has, but not over `-c user.name=...`.
pub fn git_command(dir: &Path) -> Command {
    let mut command = Command::new("git");
    command.current_dir(dir).envs(GIT_TEST_ENV);
    command
}

/// Runs `git`, which must succeed, and returns what it prints.
pub fn git(dir: &Path, args: &[&str]) -> String {
    stdout(git_command(dir).args(args)).trim().to_string()
}

/// Creates an empty repository on the branch `main`, and the directories above it.
pub fn init(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    git(dir, &["init", "-q", "-b", "main"]);
}

/// `gitter` in `dir`.
pub fn gitter_command(dir: &Path) -> Command {
    let mut command = Command::new(GITTER);
    command.current_dir(dir).envs(GIT_TEST_ENV).env_remove("CLICOLOR_FORCE");
    command
}

/// `gitter` in the directory of this project, with the repositories in `.local`. The defaults in
/// `.gitter/config.toml` are for people who work here, and must not matter.
pub fn gitter_here() -> Command {
    let mut command = gitter_command(Path::new("."));
    command.arg("--no-defaults");
    command
}

/// `gitter -C <dir>`, started in the directory of this project.
pub fn gitter_command_for(dir: &Path) -> Command {
    let mut command = gitter_here();
    command.arg("-C").arg(dir);
    command
}

/// Runs the command, whether it succeeds or not.
pub fn outcome(command: &mut Command) -> Outcome {
    let output = command.output().unwrap();
    let text = |bytes| String::from_utf8(bytes).unwrap();
    (output.status.code().unwrap(), text(output.stdout), text(output.stderr))
}

/// For a time limit that some commands must reach and others must not. On a busy computer, a second can
/// be too short even for `echo`, so this tries again with more time. `attempt` gets the limit, and
/// returns what has happened and what should have.
pub fn with_time_limit<T: PartialEq + Debug>(attempt: impl Fn(&str) -> (T, T)) {
    for limit in ["1s", "4s"] {
        let (found, expected) = attempt(limit);
        if found == expected {
            return;
        }
    }
    let (found, expected) = attempt("15s");
    assert_eq!(found, expected);
}

/// Runs the command, which must succeed, and returns its stdout.
pub fn stdout(command: &mut Command) -> String {
    let (status, out, err) = outcome(command);
    assert_eq!(status, 0, "{command:?}: {err}");
    out
}
