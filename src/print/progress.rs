//! The progress of commands that run: `|███▊      |  38%  15/40 done, waiting for ./libs/api`.

use crate::status_line;
use crate::style::{allows_unicode, display_width};
use colored::{Color, Colorize};
use std::env;
use std::sync::LazyLock;

/// Shows how many commands have ended, and the repository `path` whose result comes next, until
/// something else is printed. Only on a terminal.
pub fn show_progress(ended: usize, total: usize, path: &str) {
    if let Some(width) = status_line::width() {
        let look = Look {
            blocks: allows_unicode() && *HAS_BLOCKS,
            colors: if status_line::is_colored() { *COLORS } else { Colors::None },
        };
        status_line::show(&line(ended, total, path, width, look));
    }
}

/// What the bar is made of.
#[derive(Clone, Copy)]
struct Look {
    blocks: bool,
    colors: Colors,
}

/// How many colors there are. With fewer, the bar changes in larger steps.
#[derive(Clone, Copy)]
enum Colors {
    None,
    /// The usual ones, which every terminal with colors has.
    Few,
    /// 256 of them.
    Many,
    All,
}

static COLORS: LazyLock<Colors> = LazyLock::new(|| {
    let is =
        |name: &str, matches: fn(&str) -> bool| env::var(name).is_ok_and(|value| matches(&value));
    // The same values as in `colored`, which would replace the color otherwise.
    if is("COLORTERM", |value| ["truecolor", "24bit"].contains(&value)) {
        Colors::All
    } else if is("TERM", |value| value.contains("256color")) {
        Colors::Many
    } else {
        Colors::Few
    }
});

/// From red at 0% to green at 100%, with yellow between them. All of them are soft, except where the
/// terminal decides what they look like.
fn color(percent: usize, colors: Colors) -> Option<Color> {
    const RED: [usize; 3] = [214, 100, 100];
    const YELLOW: [usize; 3] = [214, 184, 104];
    const GREEN: [usize; 3] = [124, 190, 116];
    /// Similar ones of the 256 colors, each next to the one before.
    const STEPS: [u8; 7] = [167, 173, 179, 185, 149, 150, 114];
    let percent = percent.min(100);
    match colors {
        Colors::None => None,
        Colors::Few if percent < 34 => Some(Color::Red),
        Colors::Few if percent < 67 => Some(Color::Yellow),
        Colors::Few => Some(Color::Green),
        Colors::Many => Some(Color::AnsiColor(STEPS[percent * STEPS.len() / 101])),
        Colors::All => {
            let (from, to, part) = if percent < 50 {
                (RED, YELLOW, percent)
            } else {
                (YELLOW, GREEN, percent - 50)
            };
            let mix = |i: usize| ((from[i] * (50 - part) + to[i] * part) / 50) as u8;
            Some(Color::TrueColor {
                r: mix(0),
                g: mix(1),
                b: mix(2),
            })
        }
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
fn line(ended: usize, total: usize, path: &str, width: usize, look: Look) -> String {
    let percent = (ended * 100).checked_div(total).unwrap_or(0);
    let words = format!("{percent:>3}%  ");
    if width >= LEAST_WITH_BAR {
        let bar = bar(ended, total, (width / 4).min(30), look.blocks);
        let left = width.saturating_sub(display_width(&bar) + 1 + display_width(&words));
        // Its ends too, as there is nothing else at 0%.
        let bar = match color(percent, look.colors) {
            Some(color) => bar.color(color).to_string(),
            None => bar,
        };
        return format!("{bar} {words}{}", text(ended, total, path, left));
    }
    let left = width.saturating_sub(display_width(&words));
    words + &text(ended, total, path, left)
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
    use super::{Colors, Look, bar, color, line, text};
    use crate::style::display_width;
    use colored::Color;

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
    fn the_color_goes_from_red_to_green() {
        let rgb = |percent| match color(percent, Colors::All) {
            Some(Color::TrueColor { r, g, b }) => [r, g, b],
            other => panic!("{other:?}"),
        };
        let expected =
            [[214, 100, 100], [214, 142, 102], [214, 184, 104], [169, 187, 110], [124, 190, 116]];
        assert_eq!([0, 25, 50, 75, 100].map(rgb), expected);
        for percent in 1..=100 {
            let (old, new) = (rgb(percent - 1), rgb(percent));
            assert_ne!(old, new, "{percent}");
            assert!(old.iter().zip(new).all(|(old, new)| old.abs_diff(new) <= 2), "{percent}");
        }
        let many = [0, 14, 15, 50, 86, 87, 100].map(|percent| color(percent, Colors::Many));
        let expected = [167, 167, 173, 185, 150, 114, 114];
        assert_eq!(many, expected.map(|code| Some(Color::AnsiColor(code))));
        let few = [0, 33, 34, 66, 67, 100].map(|percent| color(percent, Colors::Few));
        let (red, yellow, green) = (Color::Red, Color::Yellow, Color::Green);
        assert_eq!(few, [red, red, yellow, yellow, green, green].map(Some));
        assert_eq!(color(50, Colors::None), None);
    }

    #[test]
    fn progress_fits_into_the_terminal() {
        let api = "./libs/api";
        let look = |blocks| Look { blocks, colors: Colors::None };
        assert_eq!(
            line(16, 40, api, 77, look(true)),
            "|███████▌           |  40%  16/40 done, waiting for ./libs/api"
        );
        assert_eq!(
            line(16, 40, api, 77, look(false)),
            "[#######------------]  40%  16/40 done, waiting for ./libs/api"
        );
        assert_eq!(line(3, 40, api, 49, look(true)), "  7%   3/40 done, waiting for ./libs/api");
        let long = "./a/very/long/path/to/some/repository/in/a/deep/directory/with/a/long/name";
        for width in 27..200 {
            for blocks in [true, false] {
                let line = line(7, 40, long, width, look(blocks));
                assert!(display_width(&line) <= width, "{width}: {line}");
            }
        }
        assert_eq!(text(12, 40, api, 33), "12/40 done, waiting for ...bs/api");
        // Each of these takes two columns.
        assert_eq!(text(1, 2, "./\u{4f60}\u{597d}", 27), "1/2 done, waiting for ...\u{597d}");
        assert_eq!(text(12, 40, api, 27), "12/40 done");
    }
}
