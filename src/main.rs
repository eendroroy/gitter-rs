#[macro_use]
mod placeholder;
mod cli;
mod directory;
mod help;
mod macros;
mod meta;
mod repository;
mod style;

use crate::cli::gitter::{GitArgs, Gitter, GitterCommand, HowArgs, expand_attached_values};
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

    let mut cli = Gitter::parse_from(expand_attached_values(std::env::args_os()));
    // Text is always built with color. Printing it through `anstream` takes the color out again,
    // separately for stdout and stderr, where it is not wanted.
    colored::control::set_override(true);
    anstream::ColorChoice::from(cli.output.color).write_global();

    let (repo, mut output) = (&cli.repo, cli.output.clone());
    let mut command = match (cli.command, cli.git_args) {
        (Some(command), _) => command,
        (None, args) if !args.is_empty() => {
            GitterCommand::Git(GitArgs { how: HowArgs::default(), args })
        }
        (None, _) => Gitter::command()
            .error(ErrorKind::MissingSubcommand, "a command or git arguments are required")
            .exit(),
    };

    // Before or after `meta`, the flag means the same as after the subcommand.
    if let GitterCommand::Meta(args) = &mut command {
        cli.how.dry_run |= args.dry_run;
        if let Some(dry_run) = args.dry_run_mut() {
            *dry_run |= std::mem::take(&mut cli.how.dry_run);
        }
    }

    let how = match &command {
        GitterCommand::Git(args) => Some(args.how),
        GitterCommand::Exec(args) => Some(args.how),
        GitterCommand::Bash(args) => Some(args.how),
        GitterCommand::Script(args) => Some(args.how),
        _ => None,
    };
    // Never ignore an option silently: without `--dry-run`, the command would run for real.
    let misplaced = match cli.how {
        _ if how.is_some() => None,
        HowArgs { dry_run: true, .. } => Some((
            "--dry-run",
            "git, exec, bash, script, and meta init, add, remove, dump and sync",
        )),
        HowArgs { jobs: Some(_), .. } => Some(("--jobs", "git, exec, bash and script")),
        HowArgs { fail_fast: true, .. } => Some(("--fail-fast", "git, exec, bash and script")),
        HowArgs { plain: true, .. } => Some(("--plain", "git, exec, bash and script")),
        _ => None,
    };
    if let Some((option, commands)) = misplaced {
        let message = format!("{option} before the command applies to {commands} only");
        Gitter::command().error(ErrorKind::ArgumentConflict, message).exit();
    }
    let how = how.unwrap_or_default();
    output.dry_run = cli.how.dry_run || how.dry_run;
    output.jobs = how.jobs.or(cli.how.jobs).unwrap_or(1).into();
    output.fail_fast = cli.how.fail_fast || how.fail_fast;
    output.plain = cli.how.plain || how.plain;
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
