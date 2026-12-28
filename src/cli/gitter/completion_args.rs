use crate::cli::gitter::Shell;
use clap::builder::PossibleValue;
use clap::{Args, ValueEnum};

#[derive(Args, Debug)]
pub struct CompletionArgs {
    /// Shell to generate completion for (defaults to $SHELL)
    #[arg(value_enum, value_name = "SHELL")]
    pub shell: Option<Completion>,
}

#[derive(Clone, Copy, Debug)]
pub enum Completion {
    Script(Shell),
    /// The saved commands, for the scripts to ask for when the Tab key is pressed. It is no option
    /// of `gitter run`, as versions without that command would run it in every repository.
    Saved,
}

impl ValueEnum for Completion {
    fn value_variants<'a>() -> &'a [Self] {
        &[
            Self::Script(Shell::Bash),
            Self::Script(Shell::Elvish),
            Self::Script(Shell::Fish),
            Self::Script(Shell::PowerShell),
            Self::Script(Shell::Zsh),
            Self::Saved,
        ]
    }

    fn to_possible_value(&self) -> Option<PossibleValue> {
        match self {
            Self::Script(shell) => shell.to_possible_value(),
            Self::Saved => Some(PossibleValue::new("saved").hide(true)),
        }
    }
}
