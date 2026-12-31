//! A line at the bottom of the terminal that disappears again, for progress. An empty line is above it.
//! Whatever `gitter` prints clears both first, so that it appears in their place.

use anstream::{AutoStream, ColorChoice};
use std::io::{self, IsTerminal, Write};
use std::sync::{LazyLock, Mutex};
use terminal_size::terminal_size_of;

struct Line {
    is_drawn: bool,
    /// Whether `gitter` ends, so that no more may appear.
    is_closed: bool,
}

static LINE: Mutex<Line> = Mutex::new(Line {
    is_drawn: false,
    is_closed: false,
});

/// Whether standard error can take back what it shows.
static CAN_CLEAR: LazyLock<bool> = LazyLock::new(|| {
    io::stderr().is_terminal() && std::env::var_os("TERM").is_none_or(|term| term != "dumb")
});

/// The columns that `^C` takes, which the terminal itself writes behind the line.
const ECHO: usize = 2;
/// In a terminal with fewer columns, nothing useful fits.
const LEAST: usize = 30;

/// To the start of the line, clear all from there on, and go up to the empty line.
const ERASE: &str = "\r\x1b[J\x1b[A";

/// How many columns a text for `show` can have, or `None` if it would not be shown. A longer one
/// would continue on the next line, and could not be cleared.
pub fn width() -> Option<usize> {
    if !*CAN_CLEAR {
        return None;
    }
    let columns = terminal_size_of(io::stderr()).map_or(80, |(width, _)| usize::from(width.0));
    (columns >= LEAST).then(|| columns - 1 - ECHO)
}

/// Whether a text for `show` may have colors: they are not taken out again.
pub fn is_colored() -> bool {
    AutoStream::choice(&io::stderr()) != ColorChoice::Never
}

/// Shows `text`, in place of the one before. The cursor must be at the start of a line.
pub fn show(text: &str) {
    let mut line = LINE.lock().expect("nothing panics while it has the lock");
    if !line.is_closed {
        // Both at once, as the line would flicker otherwise.
        write(&format!("{}{text}\x1b[K", if line.is_drawn { "\r" } else { "\n" }));
        line.is_drawn = true;
    }
}

pub fn clear() {
    erase(&mut LINE.lock().expect("nothing panics while it has the lock"));
}

/// Clears it for good.
pub fn close() {
    let mut line = LINE.lock().expect("nothing panics while it has the lock");
    erase(&mut line);
    line.is_closed = true;
}

fn erase(line: &mut Line) {
    if line.is_drawn {
        write(ERASE);
        line.is_drawn = false;
    }
}

/// `always`, as moving the cursor does not depend on whether colors are wanted. On Windows, it makes
/// the terminal understand it.
fn write(text: &str) {
    let _ = AutoStream::always(io::stderr()).write_all(text.as_bytes());
}
