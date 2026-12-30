use crate::cli::gitter::{BoolChoice, ColorChoice, HowArgs};
use crate::program::Limit;
use clap::Args;

/// Controls what is printed around each command's output
#[derive(Args, Debug, Clone)]
pub struct OutputArgs {
    /// Show or hide the command that is run [default: always]
    #[arg(short = 'c', long, value_name = "WHEN", global = true)]
    pub show_command: Option<BoolChoice>,

    /// Show or hide the line about each repository [default: always]
    #[arg(short = 'i', long, value_name = "WHEN", global = true)]
    pub show_info: Option<BoolChoice>,

    /// Hide the standard output of the commands
    #[arg(short, long, global = true)]
    pub quiet: bool,

    // `parse_args` applies it, as it is needed before all arguments are parsed.
    /// Color gitter's own output
    ///
    /// `auto` colors only what goes to a terminal.
    #[arg(long, value_name = "WHEN", default_value = "auto", global = true)]
    pub color: ColorChoice,

    // `parse_args` applies it too.
    /// Ignore the defaults from the configuration files
    ///
    /// For scripts, or to turn off a flag that is on by default. Saved commands still work.
    #[arg(long, global = true)]
    #[expect(dead_code)]
    pub no_defaults: bool,

    /// Set from the `--dry-run` flag of the command being run
    #[arg(skip)]
    pub dry_run: bool,

    /// Set from the `--jobs` option of the command being run
    #[arg(skip)]
    pub jobs: usize,

    /// Set from the `--fail-fast` flag of the command being run
    #[arg(skip)]
    pub fail_fast: bool,

    /// Set from the `--timeout` option of the command being run
    #[arg(skip)]
    pub timeout: Option<Limit>,

    /// Set from the `--plain` flag of the command being run
    #[arg(skip)]
    pub plain: bool,

    /// Set from the `--json` flag of the command being run
    #[arg(skip)]
    pub json: bool,
}

impl OutputArgs {
    /// These options, with those for how to run the command.
    pub fn with(self, how: &HowArgs) -> Self {
        Self {
            dry_run: how.dry_run,
            jobs: how.jobs.unwrap_or(1).into(),
            fail_fast: how.fail_fast,
            timeout: how.timeout,
            plain: how.plain,
            json: how.json,
            ..self
        }
    }

    pub fn shows_info(&self) -> bool {
        !self.json && self.shows(&self.show_info)
    }

    pub fn shows_command(&self) -> bool {
        self.shows(&self.show_command)
    }

    /// `--plain` only changes the default, so that it never overrules another option.
    fn shows(&self, choice: &Option<BoolChoice>) -> bool {
        choice.as_ref().map_or(!self.plain, |choice| *choice == BoolChoice::Always)
    }
}
