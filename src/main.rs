#[macro_use]
mod placeholder;
mod address;
mod cli;
mod commands;
mod config;
mod contract;
mod crash;
mod execute;
mod failed;
mod find;
mod flow;
mod macros;
mod meta;
mod print;
mod program;
mod replace;
mod repository;
mod status_line;
mod style;
mod validate;
mod workspace;

use crate::style::Palette;
use std::process::ExitCode;
use std::sync::LazyLock;

pub static STYLE: LazyLock<Palette> = LazyLock::new(Palette::default);
pub static IGNORE_FILE: &str = ".gitterignore";
pub static META_FILE: &str = ".gitter.meta.toml";

/// Stops quietly once nothing reads the output any more, as in `gitter list | head`. Rust ignores
/// the signal for that by default, and `println!` then reports an error.
#[cfg(unix)]
fn stop_on_closed_pipe() {
    // SAFETY: restores a default action, before any other thread or signal handler exists.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
}

/// Reads clones without the contents of old files, which older versions of git mark with this
/// extension. Only commits and files on disk are read, so nothing is missed.
fn accept_partial_clones() {
    // SAFETY: nothing has used libgit2 yet, and there is no other thread.
    let result = unsafe { git2::opts::set_extensions(&["partialclone"]) };
    result.expect("the name of an extension is valid");
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    #[cfg(unix)]
    stop_on_closed_pipe();
    accept_partial_clones();

    // Text is always built with color. Printing it through `anstream` takes the color out again,
    // separately for stdout and stderr, where it is not wanted.
    colored::control::set_override(true);
    match flow::run(std::env::args_os()).await {
        Ok(outcome) => outcome.into(),
        Err(stop) => {
            print_error!("{}", stop.message);
            stop.status.into()
        }
    }
}
