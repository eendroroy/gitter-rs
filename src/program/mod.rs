//! Starts other programs, several at once and with a time limit, and stops them.

mod command;
mod limit;
#[cfg(unix)]
mod processes;
mod run_parallel;
mod stop;

pub use command::command;
pub use limit::Limit;
pub use run_parallel::{Finished, problem, run_parallel};
pub use stop::{end_all, start};
