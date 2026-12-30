use clap::{Args, ValueEnum, ValueHint};

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum HelpTopic {
    /// Placeholders usable in templates, commands and scripts
    Placeholders,
    /// `.gitterignore` file format
    Gitterignore,
    /// Filter expression syntax
    Filters,
    /// Shell completion setup
    Completions,
    /// Configuration file for defaults and saved commands
    Config,
    /// The command `list`
    #[value(aliases = ["ls", "l"])]
    List,
    /// The command `git`
    #[value(alias = "g")]
    Git,
    /// The command `exec`
    #[value(alias = "e")]
    Exec,
    /// The command `bash`
    #[value(alias = "b")]
    Bash,
    /// The command `script`
    #[value(alias = "s")]
    Script,
    /// The command `run`
    Run,
    /// The command `tidy`
    Tidy,
    /// The command `meta`
    Meta,
    /// The command `completion`
    Completion,
    /// The command `man`
    Man,
    /// The command `help`
    Help,
}

#[derive(Args, Debug)]
pub struct HelpArgs {
    /// Topic or command to explain (omit for the general help)
    #[arg(value_enum)]
    pub topic: Option<HelpTopic>,

    /// Command of `meta` to explain, as in `gitter help meta sync`
    #[arg(value_name = "COMMAND", value_hint = ValueHint::Other)]
    pub subcommand: Option<String>,
}
