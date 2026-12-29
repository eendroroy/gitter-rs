mod command_line;

pub use command_line::{command_line, gitter_line, one_line, show_controls};

use colored::{Color, ColoredString, Colorize, Styles};
use std::io;
use std::string::ToString;
use std::sync::LazyLock;
use std::vec;
use unicode_width::UnicodeWidthStr;

pub static ERROR: LazyLock<ColoredString> = LazyLock::new(|| "error: ".red().bold());
pub static WARN: LazyLock<ColoredString> = LazyLock::new(|| "warning: ".yellow().bold());

/// A line to append to an error or a warning, which says what to do about it.
pub fn tip(text: &str) -> String {
    format!("\n  {} {text}", "tip:".green())
}

/// What went wrong, without the error number that Rust adds.
pub fn reason(error: &io::Error) -> String {
    let text = error.to_string();
    let Some(code) = error.raw_os_error() else {
        return text;
    };
    text.trim_end_matches(&format!(" (os error {code})")).to_string()
}

/// Columns that `text`, without escape codes, takes up in a terminal: two for a character such as
/// `日`, none for a combining accent.
pub fn display_width(text: &str) -> usize {
    text.width()
}

/// The spaces that `text` lacks to be `width` columns wide.
pub fn padding(text: &str, width: usize) -> String {
    " ".repeat(width.saturating_sub(display_width(text)))
}

const PLAIN: Option<Color> = None;

macro_rules! new_style {
    (right_align: $right_align:expr, $color:expr, $($style:expr),*) => {
        ComponentStyle {
            right_align: $right_align,
            color: $color.into(),
            styles: vec![$($style),*],
        }
    };
    ($color:expr, $($style:expr),*) => {
        ComponentStyle {
            right_align: false,
            color: $color.into(),
            styles: vec![$($style),*],
        }
    };
}

#[derive(Debug, Clone)]
pub struct ComponentStyle {
    pub right_align: bool,
    /// `None` is the terminal's own text color, which suits any background.
    pub color: Option<Color>,
    pub styles: Vec<Styles>,
}

impl ComponentStyle {
    pub fn apply(&self, text: &str) -> String {
        let mut colored = ColoredString::from(text);
        colored.fgcolor = self.color;
        self.styles.iter().for_each(|style| colored.style.add(*style));
        colored.to_string()
    }
}

#[derive(Debug, Clone)]
pub struct Palette {
    pub path: ComponentStyle,
    pub nesting: ComponentStyle,
    pub repo_size: ComponentStyle,
    pub remote_name: ComponentStyle,
    pub remote_fetch: ComponentStyle,
    pub remote_push: ComponentStyle,
    pub name: ComponentStyle,
    pub branch: ComponentStyle,
    pub detached: ComponentStyle,
    pub commit_hash: ComponentStyle,
    pub author_name: ComponentStyle,
    pub author_email: ComponentStyle,
    pub relative_time: ComponentStyle,
    pub absolute_time: ComponentStyle,
    pub dirty_style: ComponentStyle,
    pub bare_style: ComponentStyle,
    pub cs_author_count: ComponentStyle,
    pub cs_top_commit_count: ComponentStyle,
    pub cs_top_author_name: ComponentStyle,
    pub cs_top_author_email: ComponentStyle,
    pub top_lang: ComponentStyle,
    pub upstream: ComponentStyle,
    pub ahead_behind: ComponentStyle,
    pub labels: ComponentStyle,
    pub repo_state: ComponentStyle,
    pub count: ComponentStyle,
    pub user: ComponentStyle,
    pub summary: ComponentStyle,
    pub missing: ComponentStyle,
    /// What `gitter` adds to a line, such as `(dry run, nothing run)`.
    pub note: ComponentStyle,
    /// The names of the details in `list --long`.
    pub detail: ComponentStyle,
    /// The lines of `list --tree`.
    pub tree: ComponentStyle,
    pub saved_command: ComponentStyle,
    pub good: ComponentStyle,
    pub bad: ComponentStyle,
}

impl Palette {
    /// The path of a repository, with its directories in another color than its name.
    pub fn repo(&self, path: &str) -> String {
        let (parent, name) = path.split_at(path.rfind('/').map_or(0, |i| i + 1));
        let parent = if parent.is_empty() { String::new() } else { self.path.apply(parent) };
        parent + &self.name.apply(name)
    }
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            path: new_style!(Color::BrightBlue, Styles::Dimmed, Styles::Bold),
            nesting: new_style!(right_align: true, Color::BrightCyan, Styles::Dimmed, Styles::Bold),
            repo_size: new_style!(Color::BrightMagenta, Styles::Dimmed),
            remote_name: new_style!(Color::Green, Styles::Bold),
            remote_fetch: new_style!(Color::Blue, Styles::Clear),
            remote_push: new_style!(Color::Yellow, Styles::Dimmed),
            name: new_style!(PLAIN, Styles::Bold),
            branch: new_style!(Color::Green, Styles::Clear),
            detached: new_style!(Color::Red, Styles::Italic),
            commit_hash: new_style!(Color::Cyan, Styles::Italic),
            author_name: new_style!(Color::BrightCyan, Styles::Clear),
            author_email: new_style!(Color::BrightBlack, Styles::Clear),
            relative_time: new_style!(right_align: true, Color::BrightRed, Styles::Clear),
            absolute_time: new_style!(PLAIN, Styles::Clear),
            dirty_style: new_style!(Color::Red, Styles::Bold, Styles::Italic),
            bare_style: new_style!(Color::BrightRed, Styles::Bold, Styles::Italic, Styles::Dimmed),
            cs_author_count: new_style!(Color::Magenta, Styles::Clear),
            cs_top_commit_count: new_style!(Color::Yellow, Styles::Bold),
            cs_top_author_name: new_style!(Color::BrightCyan, Styles::Bold),
            cs_top_author_email: new_style!(PLAIN, Styles::Dimmed),
            top_lang: new_style!(Color::BrightYellow, Styles::Dimmed, Styles::Bold),
            upstream: new_style!(Color::Blue, Styles::Italic),
            labels: new_style!(Color::Magenta, Styles::Clear),
            ahead_behind: new_style!(right_align: true, Color::BrightGreen, Styles::Clear),
            repo_state: new_style!(Color::BrightRed, Styles::Bold),
            count: new_style!(right_align: true, Color::BrightCyan, Styles::Clear),
            user: new_style!(Color::BrightBlack, Styles::Clear),
            summary: new_style!(PLAIN, Styles::Dimmed),
            missing: new_style!(PLAIN, Styles::Dimmed),
            note: new_style!(PLAIN, Styles::Dimmed),
            detail: new_style!(PLAIN, Styles::Dimmed),
            tree: new_style!(PLAIN, Styles::Dimmed),
            saved_command: new_style!(Color::Blue, Styles::Bold),
            good: new_style!(Color::Green, Styles::Clear),
            bad: new_style!(Color::Red, Styles::Clear),
        }
    }
}
