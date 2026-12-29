use crate::cli::gitter::HowArgs;
use clap::{Args, ValueHint};
use std::ffi::OsString;

/// Arguments passed to `git` in every repository
#[derive(Args, Debug)]
pub struct GitArgs {
    #[command(flatten)]
    pub how: HowArgs,

    /// Arguments passed to git (placeholders allowed)
    ///
    /// Use `--` to pass flags that clash with those of gitter.
    #[arg(
        value_name = "GIT_ARGS",
        required = true,
        trailing_var_arg = true,
        allow_hyphen_values = true,
        value_hint = ValueHint::Other
    )]
    pub args: Vec<String>,
}

/// An arbitrary program run in every repository
#[derive(Args, Debug)]
pub struct ExecArgs {
    #[command(flatten)]
    pub how: HowArgs,

    // One list, because clap would still take flags between two positionals: `exec head -n 5`.
    /// Program to run and its arguments (placeholders allowed in the arguments)
    ///
    /// Flags after the program are passed to it.
    #[arg(
        value_name = "PROGRAM",
        required = true,
        trailing_var_arg = true,
        value_hint = ValueHint::CommandWithArguments
    )]
    pub command: Vec<String>,
}

/// A bash snippet evaluated in every repository
#[derive(Args, Debug)]
pub struct BashArgs {
    #[command(flatten)]
    pub how: HowArgs,

    // Without `allow_hyphen_values`, a mistyped option is an error and not code: `bash --dryrun`.
    /// Bash code to evaluate (placeholders allowed)
    ///
    /// Flags after the code belong to it.
    #[arg(
        value_name = "COMMAND",
        required = true,
        trailing_var_arg = true,
        value_hint = ValueHint::CommandString
    )]
    pub command: Vec<String>,
}

/// A command from the configuration file
#[derive(Args, Debug)]
pub struct RunArgs {
    #[command(flatten)]
    pub how: HowArgs,

    /// Create your configuration file, with all defaults in it
    ///
    /// It never overwrites a file. --dry-run shows what it would write.
    #[arg(long, conflicts_with_all = ["name", "args"])]
    pub init: bool,

    /// With --init: create `.gitter/config.toml` in the current directory, with examples
    #[arg(long, requires = "init")]
    pub local: bool,

    /// Look for mistakes in the configuration files, and list all of them
    ///
    /// Also checks the saved commands, without running them. Exits with status 1 if there are any.
    #[arg(long, conflicts_with_all = ["init", "name", "args", "verbose"])]
    pub check: bool,

    /// Show the full gitter command that a saved command stands for
    ///
    /// Without a name, for all of them. With one, before it runs; add --dry-run to not run it.
    #[arg(short, long, conflicts_with = "init")]
    pub verbose: bool,

    /// Name of the saved command (omit to list them)
    #[arg(value_hint = ValueHint::Other)]
    pub name: Option<String>,

    /// More arguments for the end of the command
    #[arg(last = true, value_hint = ValueHint::Other)]
    pub args: Vec<OsString>,
}
