use crate::STYLE;
use crate::cli::command_line::{BoolChoice, RepoArgs};
use crate::meta::Metadata;
use crate::repository::properties::shown_path;
use crate::style::{display_width, one_line, padding};
use crate::{eprintln, println};
use colored::{Color, Colorize};

/// The first column of a row: what is, was or (in a dry run) would be the case for a repository.
/// The totals follow the order here.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mark {
    Ok,
    Dirty,
    Missing,
    WrongRemote,
    WrongBranch,
    Untracked,
    Create,
    Replace,
    Add,
    Update,
    Remove,
    Clone,
    Delete,
    Keep,
    Skip,
    Failed,
}

impl Mark {
    /// The word for a state, or the words for an action that is planned and done.
    fn words(self) -> (&'static str, Option<&'static str>) {
        match self {
            Mark::Ok => ("ok", None),
            Mark::Dirty => ("dirty", None),
            Mark::Missing => ("missing", None),
            Mark::WrongRemote => ("wrong-remote", None),
            Mark::WrongBranch => ("wrong-branch", None),
            Mark::Untracked => ("untracked", None),
            Mark::Create => ("create", Some("created")),
            Mark::Replace => ("replace", Some("replaced")),
            Mark::Add => ("add", Some("added")),
            Mark::Update => ("update", Some("updated")),
            Mark::Remove => ("remove", Some("removed")),
            Mark::Clone => ("clone", Some("cloned")),
            Mark::Delete => ("delete", Some("deleted")),
            Mark::Keep => ("keep", Some("kept")),
            Mark::Skip => ("skip", Some("skipped")),
            Mark::Failed => ("failed", None),
        }
    }

    pub fn text(self, dry_run: bool) -> &'static str {
        match self.words() {
            (_, Some(done)) if !dry_run => done,
            (word, _) => word,
        }
    }

    fn color(self) -> Color {
        match self {
            Mark::Ok | Mark::Create | Mark::Add | Mark::Clone => Color::Green,
            Mark::Dirty | Mark::Replace | Mark::Update | Mark::Keep | Mark::Skip => Color::Yellow,
            Mark::Untracked => Color::Cyan,
            Mark::Missing
            | Mark::WrongRemote
            | Mark::WrongBranch
            | Mark::Remove
            | Mark::Delete
            | Mark::Failed => Color::Red,
        }
    }

    /// Whether the metafile and the workspace disagree, which makes the command exit with 1.
    pub fn is_problem(self) -> bool {
        matches!(self, Mark::Missing | Mark::WrongRemote | Mark::WrongBranch | Mark::Failed)
    }
}

/// Widths of the path and branch columns.
#[derive(Default)]
pub struct Columns {
    path: usize,
    branch: usize,
}

impl Columns {
    /// Columns that fit `rows` of a path and a branch, or unaligned ones with `--align never`.
    pub fn new<P: AsRef<str>, B: AsRef<str>>(
        repo: &RepoArgs,
        rows: impl IntoIterator<Item = (P, B)>,
    ) -> Self {
        let mut columns = Columns::default();
        if repo.align == BoolChoice::Always {
            for (path, branch) in rows {
                columns.path = columns.path.max(display_width(path.as_ref()));
                columns.branch = columns.branch.max(display_width(branch.as_ref()));
            }
        }
        columns
    }

    pub fn of(repo: &RepoArgs, repos: &[Metadata]) -> Self {
        Self::new(repo, repos.iter().map(|m| (shown_path(&m.path), branch_text(m))))
    }

    pub fn line(&self, meta: &Metadata, note: &str) -> String {
        let branch = branch_text(meta);
        let styled = match &meta.branch {
            Some(_) => STYLE.branch.apply(branch),
            None => STYLE.missing.apply(branch),
        };
        let path = shown_path(&meta.path);
        let mut line = pad(STYLE.repo(&path), &path, self.path);
        line.push_str("  ");
        if note.is_empty() {
            line.push_str(&styled);
        } else {
            line.push_str(&pad(styled, branch, self.branch));
            line.push_str("  ");
            line.push_str(note);
        }
        line
    }
}

fn branch_text(meta: &Metadata) -> &str {
    meta.branch.as_deref().unwrap_or("-")
}

/// Pads `styled` by the width of its plain text, which escape codes do not count towards.
fn pad(mut styled: String, plain: &str, width: usize) -> String {
    styled.push_str(&padding(plain, width));
    styled
}

/// Prints one row per repository, and their totals on stderr.
pub struct Report {
    columns: Columns,
    mark_width: usize,
    dry_run: bool,
    on_stderr: bool,
    counts: Vec<(Mark, usize)>,
}

impl Report {
    /// `marks` are the ones that may occur, to align the rows before all of them are known.
    pub fn new(repo: &RepoArgs, columns: Columns, marks: &[Mark], dry_run: bool) -> Self {
        let width = marks.iter().map(|m| display_width(m.text(dry_run))).max().unwrap_or(0);
        Report {
            columns,
            mark_width: if repo.align == BoolChoice::Always { width } else { 0 },
            dry_run,
            on_stderr: false,
            counts: Vec::new(),
        }
    }

    /// Rows on stderr, for commands whose results on stdout are not `gitter`'s own.
    pub fn on_stderr(mut self) -> Self {
        self.on_stderr = true;
        self
    }

    /// Any lines of `note` after the first are indented below the row.
    pub fn repo(&mut self, mark: Mark, meta: &Metadata, note: &str) {
        let mut lines = note.lines();
        let line = self.columns.line(meta, lines.next().unwrap_or(""));
        self.row(mark, &line);
        for line in lines {
            println!("{:width$}  {}", "", line, width = self.mark_width);
        }
    }

    /// A repository that the metafile knows nothing about, with its path as it is to be shown.
    pub fn path(&mut self, mark: Mark, path: &str, note: &str) {
        let styled = STYLE.repo(path);
        if note.is_empty() {
            self.row(mark, &styled);
        } else {
            self.row(mark, &format!("{}  {}", pad(styled, path, self.columns.path), note));
        }
    }

    /// One branch of a repository.
    pub fn branch(&mut self, mark: Mark, path: &str, branch: &str, note: &str) {
        let path = pad(STYLE.repo(path), path, self.columns.path);
        let branch = &one_line(branch);
        let branch = pad(STYLE.branch.apply(branch), branch, self.columns.branch);
        self.row(mark, &format!("{path}  {branch}  {note}"));
    }

    pub fn row(&mut self, mark: Mark, text: &str) {
        let word = mark.text(self.dry_run);
        let styled = word.color(mark.color()).bold().to_string();
        let row = format!("{}  {}", pad(styled, word, self.mark_width), text);
        if self.on_stderr {
            eprintln!("{row}");
        } else {
            println!("{row}");
        }
        self.count(mark, 1);
    }

    /// Adds repositories to the totals without a row.
    pub fn count(&mut self, mark: Mark, number: usize) {
        match self.counts.iter_mut().find(|(m, _)| *m == mark) {
            Some((_, count)) => *count += number,
            None if number > 0 => self.counts.push((mark, number)),
            None => {}
        }
    }

    pub fn has_problems(&self) -> bool {
        self.counts.iter().any(|(mark, _)| mark.is_problem())
    }

    /// Prints the totals, or `empty` if there were no rows.
    pub fn summary(&self, empty: &str) {
        let mut counts = self.counts.clone();
        counts.sort_by_key(|(mark, _)| *mark);
        let counts: Vec<String> = counts
            .iter()
            .map(|(mark, count)| {
                let to = if self.dry_run && mark.words().1.is_some() { "to " } else { "" };
                let text = format!("{} {}{}", count, to, mark.text(self.dry_run));
                text.color(mark.color()).to_string()
            })
            .collect();
        let text = if counts.is_empty() { empty.to_string() } else { counts.join(", ") };
        if self.dry_run {
            eprintln!("{} {}", text, STYLE.note.apply("(dry run, nothing changed)"));
        } else {
            eprintln!("{}", text);
        }
    }
}
