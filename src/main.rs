#[macro_use]
mod placeholder;
mod cli;
mod config;
mod directory;
mod failed;
mod help;
mod macros;
mod meta;
mod repository;
mod stop;
mod style;

use crate::cli::gitter::{
    GitArgs, GitterCommand, HowArgs, command as command_line, parse_args, reject_mistyped,
};
use crate::cli::processor::{
    bash, completion, exec, git, help, list, man, meta, run, script, tidy,
};
use crate::style::Palette;
use clap::error::ErrorKind;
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
async fn main() {
    #[cfg(unix)]
    stop_on_closed_pipe();
    accept_partial_clones();

    // Text is always built with color. Printing it through `anstream` takes the color out again,
    // separately for stdout and stderr, where it is not wanted.
    colored::control::set_override(true);
    let cli = parse_args(std::env::args_os());

    let (repo, mut output) = (&cli.repo, cli.output.clone());
    let command = match (cli.command, cli.git_args) {
        (Some(command), _) => command,
        (None, args) if !args.is_empty() => {
            reject_mistyped(&args);
            GitterCommand::Git(GitArgs { how: HowArgs::default(), args })
        }
        (None, _) => command_line()
            .error(ErrorKind::MissingSubcommand, "a command or git arguments are required")
            .exit(),
    };
    output.dry_run = cli.how.dry_run;
    output.jobs = cli.how.jobs.unwrap_or(1).into();
    output.fail_fast = cli.how.fail_fast;
    output.timeout = cli.how.timeout;
    output.plain = cli.how.plain;
    output.json = cli.how.json;
    let output = &output;

    match command {
        GitterCommand::List(args) => list(repo, &args).await,
        GitterCommand::Git(args) => git(repo, output, &args).await,
        GitterCommand::Exec(args) => exec(repo, output, &args).await,
        GitterCommand::Bash(args) => bash(repo, output, &args).await,
        GitterCommand::Script(args) => script(repo, output, &args).await,
        GitterCommand::Meta(args) => meta(repo, &args).await,
        GitterCommand::Tidy(args) => tidy(repo, &args).await,
        GitterCommand::Run(args) => run(&args, output.dry_run),
        GitterCommand::Completion(args) => completion(&args),
        GitterCommand::Man(args) => man(repo, &args),
        GitterCommand::Help(args) => help(&args),
    }
}
