use clap::{Args, ValueHint};

/// Arguments passed to `git` in every repository
#[derive(Args, Debug)]
pub struct GitArgs {
    /// Show what would run in each repository without running it
    #[arg(short = 'n', long)]
    pub dry_run: bool,

    /// Arguments passed to git (placeholders allowed). Use `--` to pass flags that clash with gitter's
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
    /// Show what would run in each repository without running it
    #[arg(short = 'n', long)]
    pub dry_run: bool,

    // One list, because clap would still take flags between two positionals: `exec head -n 5`.
    /// Program to run and its arguments (placeholders allowed in the arguments). Flags after the
    /// program are passed to it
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
    /// Show what would run in each repository without running it
    #[arg(short = 'n', long)]
    pub dry_run: bool,

    /// Bash code to evaluate (placeholders allowed). Use `--` to pass flags that clash with gitter's
    #[arg(
        value_name = "COMMAND",
        required = true,
        trailing_var_arg = true,
        allow_hyphen_values = true,
        value_hint = ValueHint::CommandString
    )]
    pub command: Vec<String>,
}
