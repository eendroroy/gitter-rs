use crate::status_line;
use crate::style::display_width;

/// Shows how many commands have ended, and the repository `path` whose result comes next, until
/// something else is printed. Only on a terminal.
pub fn show_progress(ended: usize, total: usize, path: &str) {
    if let Some(width) = status_line::width() {
        let text = text(ended, total, path, width);
        status_line::show(&text, display_width(&text));
    }
}

/// The text in at most `width` columns. Of a long path, the end says more than the start.
fn text(ended: usize, total: usize, path: &str, width: usize) -> String {
    let done = format!("{ended}/{total} done");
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
    use super::text;

    #[test]
    fn progress_fits_into_the_terminal() {
        assert_eq!(text(12, 40, "./libs/api", 77), "12/40 done, waiting for ./libs/api");
        assert_eq!(text(12, 40, "./libs/api", 34), "12/40 done, waiting for ./libs/api");
        assert_eq!(text(12, 40, "./libs/api", 33), "12/40 done, waiting for ...bs/api");
        // Each of these takes two columns.
        assert_eq!(text(1, 2, "./\u{4f60}\u{597d}", 27), "1/2 done, waiting for ...\u{597d}");
        assert_eq!(text(12, 40, "./libs/api", 27), "12/40 done");
    }
}
