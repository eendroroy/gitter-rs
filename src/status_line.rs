//! A line at the bottom of the terminal that disappears again, for progress. Whatever `gitter` prints
//! clears it first.

use std::io::{self, IsTerminal, Write};
use std::sync::{LazyLock, Mutex};
use terminal_size::terminal_size_of;

struct Line {
    /// How many columns it has now, or 0 if there is none.
    drawn: usize,
    /// Whether `gitter` ends, so that no more may appear.
    closed: bool,
}

static LINE: Mutex<Line> = Mutex::new(Line { drawn: 0, closed: false });

/// Whether standard error can take back what it shows.
static CAN_CLEAR: LazyLock<bool> = LazyLock::new(|| {
    io::stderr().is_terminal() && std::env::var_os("TERM").is_none_or(|term| term != "dumb")
});

/// The columns that `^C` takes, which the terminal itself writes behind the line.
const ECHO: usize = 2;
/// In a terminal with fewer columns, nothing useful fits.
const LEAST: usize = 30;

/// How many columns a text for `show` can have, or `None` if it would not be shown. A longer one
/// would continue on the next line, and could not be cleared.
pub fn width() -> Option<usize> {
    if !*CAN_CLEAR {
        return None;
    }
    let columns = terminal_size_of(io::stderr()).map_or(80, |(width, _)| usize::from(width.0));
    (columns >= LEAST).then(|| columns - 1 - ECHO)
}

/// Replaces the line with `text`, which takes `columns`.
pub fn show(text: &str, columns: usize) {
    let mut line = LINE.lock().expect("nothing panics while it has the lock");
    if !line.closed {
        erase(&mut line);
        let _ = write!(io::stderr(), "{text}");
        line.drawn = columns;
    }
}

pub fn clear() {
    erase(&mut LINE.lock().expect("nothing panics while it has the lock"));
}

/// Clears it for good.
pub fn close() {
    let mut line = LINE.lock().expect("nothing panics while it has the lock");
    erase(&mut line);
    line.closed = true;
}

/// With spaces, as every terminal knows them.
fn erase(line: &mut Line) {
    if line.drawn > 0 {
        let _ = write!(io::stderr(), "\r{}\r", " ".repeat(line.drawn + ECHO));
        line.drawn = 0;
    }
}
