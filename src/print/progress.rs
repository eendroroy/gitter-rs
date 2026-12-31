//! The progress of commands that run: `|███▊      |  38%  15/40 done, waiting for ./libs/api`.

use crate::status_line;
use crate::style::{allows_unicode, display_width};
use std::env;
use std::sync::LazyLock;

/// Shows how many commands have ended, and the repository `path` whose result comes next, until
/// something else is printed. Only on a terminal.
pub fn show_progress(ended: usize, total: usize, path: &str) {
    if let Some(width) = status_line::width() {
        status_line::show(&line(ended, total, path, width, allows_unicode() && *HAS_BLOCKS));
    }
}

/// Whether the terminal shows parts of a block. The console of Linux has no characters for them.
static HAS_BLOCKS: LazyLock<bool> = LazyLock::new(|| {
    let locale = ["LC_ALL", "LC_CTYPE", "LANG"].iter().filter_map(env::var_os);
    let locale = locale.into_iter().find(|value| !value.is_empty()).unwrap_or_default();
    let locale = locale.to_string_lossy().to_lowercase();
    let is_console = env::var_os("TERM").is_some_and(|term| term == "linux");
    cfg!(windows) || (!is_console && (locale.contains("utf-8") || locale.contains("utf8")))
});

/// With fewer columns, there is no bar, as the text says more.
const LEAST_WITH_BAR: usize = 50;

/// All of it in at most `width` columns. The bar depends only on that, so that it never jumps.
fn line(ended: usize, total: usize, path: &str, width: usize, blocks: bool) -> String {
    let mut line = String::new();
    if width >= LEAST_WITH_BAR {
        line = bar(ended, total, (width / 4).min(30), blocks) + " ";
    }
    line += &format!("{:>3}%  ", (ended * 100).checked_div(total).unwrap_or(0));
    let left = width.saturating_sub(display_width(&line));
    line + &text(ended, total, path, left)
}

/// A bar that is `cells` long, without its ends. With `blocks`, it moves in eighths of a cell.
fn bar(ended: usize, total: usize, cells: usize, blocks: bool) -> String {
    const PARTS: [&str; 8] = ["", "▏", "▎", "▍", "▌", "▋", "▊", "▉"];
    let eighths = (ended * cells * 8).checked_div(total).unwrap_or(0).min(cells * 8);
    let (full, part) = (eighths / 8, eighths % 8);
    if !blocks {
        return format!("[{}{}]", "#".repeat(full), "-".repeat(cells - full));
    }
    let part = PARTS[part];
    let rest = cells - full - part.chars().count();
    format!("|{}{part}{}|", "█".repeat(full), " ".repeat(rest))
}

/// The words in at most `width` columns. Of a long path, the end says more than the start.
fn text(ended: usize, total: usize, path: &str, width: usize) -> String {
    // As wide as the last one, so that nothing moves.
    let digits = total.to_string().len();
    let done = format!("{ended:>digits$}/{total} done");
    let start = format!("{done}, waiting for ");
    let left = width.saturating_sub(display_width(&start));
    if display_width(path) <= left {
        return format!("{start}{path}");
    }
    let ends = path.char_indices().map(|(index, _)| &path[index..]);
    let end = ends.map(|end| format!("...{end}")).find(|end| display_width(end) <= left);
    end.map_or(done, |end| format!("{start}{end}"))
}

#[cfg(test)]
mod tests {
    use super::{bar, line, text};
    use crate::style::display_width;

    #[test]
    fn the_bar_moves_in_small_steps() {
        let bars = [0, 1, 2, 3, 4, 8, 9, 15, 16].map(|ended| bar(ended, 16, 2, true));
        let expected = ["|  |", "|▏ |", "|▎ |", "|▍ |", "|▌ |", "|█ |", "|█▏|", "|█▉|", "|██|"];
        assert_eq!(bars, expected);
        let plain = [0, 7, 8, 15, 16].map(|ended| bar(ended, 16, 2, false));
        assert_eq!(plain, ["[--]", "[--]", "[#-]", "[#-]", "[##]"]);
        assert_eq!(bar(0, 0, 2, true), "|  |");
    }

    #[test]
    fn progress_fits_into_the_terminal() {
        let api = "./libs/api";
        assert_eq!(
            line(16, 40, api, 77, true),
            "|███████▌           |  40%  16/40 done, waiting for ./libs/api"
        );
        assert_eq!(
            line(16, 40, api, 77, false),
            "[#######------------]  40%  16/40 done, waiting for ./libs/api"
        );
        assert_eq!(line(3, 40, api, 49, true), "  7%   3/40 done, waiting for ./libs/api");
        let long = "./a/very/long/path/to/some/repository/in/a/deep/directory/with/a/long/name";
        for width in 27..200 {
            for blocks in [true, false] {
                let line = line(7, 40, long, width, blocks);
                assert!(display_width(&line) <= width, "{width}: {line}");
            }
        }
        assert_eq!(text(12, 40, api, 33), "12/40 done, waiting for ...bs/api");
        // Each of these takes two columns.
        assert_eq!(text(1, 2, "./\u{4f60}\u{597d}", 27), "1/2 done, waiting for ...\u{597d}");
        assert_eq!(text(12, 40, api, 27), "12/40 done");
    }
}
