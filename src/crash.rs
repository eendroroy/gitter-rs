//! Lets the work in other repositories go on if it crashes in one, because of a mistake in
//! `gitter` or in a library.

use std::panic::{AssertUnwindSafe, catch_unwind};

/// The error of `work`, or that it has crashed. Rust has then already printed where and why.
pub fn or_crashed<T>(work: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    // Nothing sees what the work has left half done, as it is about one repository only.
    catch_unwind(AssertUnwindSafe(work))
        .unwrap_or_else(|_| Err("made gitter crash (please report it)".to_string()))
}
