#[macro_use]
mod placeholder;
mod cli;
mod directory;
mod help;
mod macros;
mod meta;
mod repository;
mod style;

use crate::cli::gitter::{GitArgs, Gitter, GitterCommand, expand_attached_values};
use crate::cli::processor::{bash, completion, exec, git, help, list, meta, script};
use crate::style::Palette;
use clap::error::ErrorKind;
use clap::{CommandFactory, Parser};
use std::sync::LazyLock;

pub static STYLE: LazyLock<Palette> = LazyLock::new(Palette::default);
pub static IGNORE_FILE: &str = ".gitterignore";
pub static META_FILE: &str = ".gitter.meta.toml";

/// Stops quietly once nothing reads the output any more, as in `gitter list | head`. Rust ignores
/// the signal for that by default, and `println!` then panics.
#[cfg(unix)]
fn stop_on_closed_pipe() {
    // SAFETY: restores a default action, before any other thread or signal handler exists.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    #[cfg(unix)]
    stop_on_closed_pipe();

    let cli = Gitter::parse_from(expand_attached_values(std::env::args_os()));
    // Text is always built with color. Printing it through `anstream` takes the color out again,
    // separately for stdout and stderr, where it is not wanted.
    colored::control::set_override(true);
    anstream::ColorChoice::from(cli.output.color).write_global();

    let (repo, mut output) = (&cli.repo, cli.output.clone());
    let command = match (cli.command, cli.git_args) {
        (Some(command), _) => command,
        (None, args) if !args.is_empty() => GitterCommand::Git(GitArgs { dry_run: false, args }),
        (None, _) => Gitter::command()
            .error(ErrorKind::MissingSubcommand, "a command or git arguments are required")
            .exit(),
    };

    let run_dry_run = match &command {
        GitterCommand::Git(args) => Some(args.dry_run),
        GitterCommand::Exec(args) => Some(args.dry_run),
        GitterCommand::Bash(args) => Some(args.dry_run),
        GitterCommand::Script(args) => Some(args.dry_run),
        _ => None,
    };
    // Never ignore the flag silently: the command would run for real.
    if cli.dry_run && run_dry_run.is_none() {
        Gitter::command()
            .error(
                ErrorKind::ArgumentConflict,
                "--dry-run before the command applies to git, exec, bash and script only",
            )
            .exit();
    }
    output.dry_run = cli.dry_run || run_dry_run.unwrap_or(false);
    let output = &output;

    match command {
        GitterCommand::List(args) => list(repo, &args).await,
        GitterCommand::Git(args) => git(repo, output, &args).await,
        GitterCommand::Exec(args) => exec(repo, output, &args).await,
        GitterCommand::Bash(args) => bash(repo, output, &args).await,
        GitterCommand::Script(args) => script(repo, output, &args).await,
        GitterCommand::Meta(args) => meta(repo, &args).await,
        GitterCommand::Completion(args) => completion(&args),
        GitterCommand::Help(args) => help(&args),
    }
}
