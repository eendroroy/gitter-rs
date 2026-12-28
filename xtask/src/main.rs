//! Tasks for working on `gitter`, run with `cargo xtask <TASK>`.

mod dist;
mod release;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

type Result<T = ()> = std::result::Result<T, String>;

const HELP: &str = "\
Tasks for working on gitter

Usage: cargo xtask <TASK> [ARGS]...

Every day:
  check                    Check formatting, Clippy and tests, as before a pull request
  fmt                      Format the code
  test [ARGS]...           Run the tests, or only some: `cargo xtask test filter`
  cov [ARGS]...            Measure test coverage (needs cargo-llvm-cov)
  bench [ARGS]...          Run the benchmarks
  install [ARGS]...        Install this working copy as `gitter`
  clean                    Delete `target` and `artifacts`

Builds, zipped in `artifacts/release` with their checksums:
  mac                      Both Mac builds (needs a Mac)
  linux                    Both Linux builds (needs cross and Docker)
  win                      Both Windows builds (needs cross and Docker)
  all                      All of them; without a Mac, those for Linux and Windows

Releases:
  release-check <VERSION>  Check that a version is ready to be tagged. Changes nothing
  release-notes <VERSION>  Print the text for the release page, from the changelog";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Runs the task that `args` start with.
fn run(args: &[String]) -> Result {
    let Some((task, args)) = args.split_first() else {
        println!("{HELP}");
        return Ok(());
    };
    match task.as_str() {
        "test" => return cargo(&["test"], args),
        "cov" => return cargo(&["llvm-cov"], args),
        "bench" => return cargo(&["bench", "--bench", "repository_commands"], args),
        "install" => return cargo(&["install", "--path", "."], args),
        "release-check" => {
            return match args {
                [version] => release::check(version),
                _ => Err("release-check needs one version, as in `release-check 0.5.0`".into()),
            };
        }
        "release-notes" => {
            return match args {
                [version] => release::print_notes(version),
                _ => Err("release-notes needs one version, as in `release-notes 0.5.0`".into()),
            };
        }
        _ => {}
    }
    let run: fn() -> Result = match task.as_str() {
        "check" => check,
        "fmt" => || cargo(&["fmt", "--all"], &[]),
        "clean" => clean,
        "mac" => || dist::build(&dist::MAC),
        "linux" => || dist::build(&dist::LINUX),
        "win" => || dist::build(&dist::WINDOWS),
        "all" => dist::build_all,
        "help" | "-h" | "--help" => || {
            println!("{HELP}");
            Ok(())
        },
        _ => return Err(format!("no task `{task}`\n  tip: `cargo xtask` lists the tasks")),
    };
    if !args.is_empty() {
        return Err(format!("`{task}` takes no arguments"));
    }
    run()
}

fn check() -> Result {
    cargo(&["fmt", "--all", "--check"], &[])?;
    cargo(&["clippy", "--workspace", "--all-targets", "--", "-D", "warnings"], &[])?;
    cargo(&["test"], &[])?;
    // On its own, as Windows cannot replace the program of xtask while it is running.
    cargo(&["test", "--package", "xtask", "--bin", "xtask"], &[])
}

fn clean() -> Result {
    let artifacts = root().join("artifacts");
    if artifacts.exists() {
        fs::remove_dir_all(&artifacts).map_err(|e| cannot("delete", &artifacts, e))?;
    }
    cargo(&["clean"], &[])
}

/// The directory of the repository.
fn root() -> PathBuf {
    let xtask = Path::new(env!("CARGO_MANIFEST_DIR"));
    xtask.parent().expect("xtask is in the repository").to_path_buf()
}

/// Runs cargo with `args` and then `more`.
fn cargo(args: &[&str], more: &[String]) -> Result {
    let program = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let args = args.iter().copied().chain(more.iter().map(String::as_str));
    run_shown("cargo", Command::new(program).args(args))
}

/// Shows a command, runs it in the repository, and fails if it does.
fn run_shown(name: &str, command: &mut Command) -> Result {
    let args: Vec<_> = command.get_args().map(|arg| arg.to_string_lossy()).collect();
    let shown = format!("{name} {}", args.join(" "));
    eprintln!("$ {shown}");
    let status = command
        .current_dir(root())
        .status()
        .map_err(|e| format!("cannot run `{name}`: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("`{shown}` failed")) }
}

/// The standard output of a command that is run in the repository, or `None` if it fails.
fn output(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program)
        .args(args)
        .current_dir(root())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    output.status.success().then_some(text)
}

fn cannot(what: &str, path: &Path, error: impl std::fmt::Display) -> String {
    format!("cannot {what} {}: {error}", path.display())
}
