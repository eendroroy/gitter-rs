//! The progress line, on a terminal of its own.
#![cfg(unix)]

use crate::support::{git, gitter_command, init, temp_dir};
use std::fs::{self, File};
use std::io::Read;
use std::os::fd::{FromRawFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// The repositories `a`, `b` and `c`.
fn workspace(name: &str) -> PathBuf {
    let root = temp_dir(&format!("progress-{name}"));
    ["a", "b", "c"].iter().for_each(|repo| init(&root.join(repo)));
    root
}

fn gitter(root: &Path, args: &[&str]) -> Command {
    let mut command = gitter_command(root);
    command
        .args(args)
        .env("TERM", "xterm")
        .env("NO_COLOR", "1")
        .env("LC_ALL", "C.UTF-8");
    command
}

/// What was written so far.
type Written = Arc<Mutex<Vec<u8>>>;

/// Starts the command on a terminal with so many columns, which collects what is written to it, until
/// the thread ends.
fn start(mut command: Command, columns: u16) -> (Child, JoinHandle<()>, Written) {
    let (mut master, mut slave) = (0, 0);
    let mut size = libc::winsize {
        ws_row: 24,
        ws_col: columns,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let none = std::ptr::null_mut();
    // SAFETY: all pointers are valid or null, and both files are only owned here.
    let (master, slave) = unsafe {
        let result = libc::openpty(&mut master, &mut slave, none, none.cast(), &mut size);
        assert_eq!(result, 0);
        (File::from_raw_fd(master), OwnedFd::from_raw_fd(slave))
    };
    command.stdout(slave.try_clone().unwrap()).stderr(slave);
    let child = command.spawn().unwrap();
    drop(command); // it has the terminal open too
    let written = Written::default();
    let all = written.clone();
    let reader = thread::spawn(move || {
        let (mut master, mut buffer) = (master, [0; 4096]);
        // On Linux, the end is an error.
        while let Ok(length @ 1..) = master.read(&mut buffer) {
            all.lock().unwrap().extend(&buffer[..length]);
        }
    });
    (child, reader, written)
}

/// All that was written.
fn written(command: Command, columns: u16) -> String {
    let (mut child, reader, written) = start(command, columns);
    child.wait().unwrap();
    reader.join().unwrap();
    text(&written)
}

/// Waits in a command until `written_after` lets it go on, however busy the computer is.
const WAIT: &str = "until [ -e \"$GO\" ]; do sleep 0.05; done";

/// All that was written. What does `WAIT` in `root` goes on once `seen` is on the terminal.
fn written_after(seen: &str, root: &Path, mut command: Command, columns: u16) -> String {
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    let go = root.join(format!("go-{}", COUNT.fetch_add(1, Ordering::Relaxed)));
    command.env("GO", &go);
    let (mut child, reader, written) = start(command, columns);
    let since = Instant::now();
    // The test then fails, as it looks for `seen` too.
    while !is_written(&written, seen) && since.elapsed() < PATIENCE {
        thread::sleep(Duration::from_millis(20));
    }
    fs::write(go, "").unwrap();
    child.wait().unwrap();
    reader.join().unwrap();
    text(&written)
}

/// How long to wait for what should take about a second.
const PATIENCE: Duration = Duration::from_secs(60);

/// `lossy`, as only a part of a character may have arrived.
fn is_written(written: &Written, text: &str) -> bool {
    String::from_utf8_lossy(&written.lock().unwrap()).contains(text)
}

fn text(written: &Written) -> String {
    String::from_utf8(written.lock().unwrap().clone()).unwrap()
}

/// What is left to see, without spaces at the end of lines. Knows what `gitter` uses: going to the
/// start of the line, down and up, and clearing the rest of the line or of the screen.
fn screen(written: &str) -> String {
    let mut lines: Vec<Vec<char>> = vec![Vec::new()];
    let (mut row, mut column) = (0, 0);
    let mut chars = written.chars();
    while let Some(c) = chars.next() {
        match c {
            '\r' => column = 0,
            '\n' => {
                row += 1;
                if row == lines.len() {
                    lines.push(Vec::new());
                }
            }
            '\u{1b}' => match (chars.next(), chars.next()) {
                (Some('['), Some('A')) => row -= 1,
                (Some('['), Some('K')) => lines[row].truncate(column),
                (Some('['), Some('J')) => {
                    lines[row].truncate(column);
                    lines.truncate(row + 1);
                }
                other => panic!("{other:?} in {written:?}"),
            },
            c => {
                let line = &mut lines[row];
                line.resize(line.len().max(column + 1), ' ');
                line[column] = c;
                column += 1;
            }
        }
    }
    let lines = lines.iter().map(|line| line.iter().collect::<String>().trim_end().to_string());
    lines.collect::<Vec<_>>().join("\n")
}

/// What is to see at the time when `text` has been written for the first time.
fn screen_with(written: &str, text: &str) -> String {
    let end = written.find(text).unwrap_or_else(|| panic!("no {text:?} in {written:?}"));
    screen(&written[..end + text.len()])
}

#[test]
fn progress_is_shown_while_it_waits_and_leaves_nothing_behind() {
    let root = workspace("waits");
    let code = format!("[ {{_name_}} != a ] || {WAIT}; echo {{_name_}} is done");
    let args = ["-j3", "-t", "{_name_}", "-c", "never", "exec", "bash", "-c", &code];
    let seen = "2/3 done, waiting for ./a";
    let text = written_after(seen, &root, gitter(&root, &args), 80);
    let bar =
        format!("|{}{}|  66%  2/3 done, waiting for ./a", "█".repeat(12) + "▋", " ".repeat(6));
    // Nothing is above it yet, but the gap is there.
    assert_eq!(screen_with(&text, seen).lines().last(), Some(bar.as_str()));
    assert_eq!(screen(&text), "a\na is done\n\nb\nb is done\n\nc\nc is done\n");
    // Not even once if it is quick.
    let quick = ["-j3", "exec", "echo", "hi"];
    let is_hidden = (0..20).any(|_| {
        let since = Instant::now();
        let text = written(gitter(&root, &quick), 80);
        // On a busy computer, it may not be quick.
        let is_quick = since.elapsed() < Duration::from_secs(1);
        assert!(!is_quick || !text.contains("waiting"), "{text:?}");
        is_quick
    });
    assert!(is_hidden, "it never took less than a second");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn progress_stays_at_the_bottom_while_results_appear_above_it() {
    let root = workspace("bottom");
    // There is never a second without a result.
    let code = "sleep 0.6; echo {_name_} is done";
    let args = ["--timeout", "1mi", "exec", "bash", "-c", code];
    let text = written(gitter(&root, &args), 80);
    // All results so far, a gap, and then the progress.
    let during = screen_with(&text, "waiting for ./c");
    let lines: Vec<_> = during.lines().rev().take(3).collect();
    assert!(lines[0].starts_with('|') && lines[0].contains("|  66%"), "{during}");
    assert_eq!(&lines[1..], ["", "b is done"], "{during}");
    assert!(during.contains("\na is done\n"), "{during}");
    let screen = screen(&text);
    assert!(
        ["a", "b", "c"]
            .iter()
            .all(|name| screen.contains(&format!("\n{name} is done\n")))
    );
    assert!(!screen.contains("waiting"), "{screen}");

    // Groups are only known at the end.
    let group = [&["--group"], &args[..]].concat();
    let text = written(gitter(&root, &group), 80);
    let during = screen_with(&text, "waiting for ./c");
    assert!(during.contains("|  66%") && !during.contains("is done"), "{during}");
    let whole = ["a", "b", "c"].map(|name| format!("1 repository: ./{name}\n{name} is done\n"));
    assert_eq!(self::screen(&text), whole.join("\n"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn progress_uses_plain_characters_where_others_may_not_work() {
    let root = workspace("plain-bar");
    let code = format!("[ {{_name_}} != a ] || {WAIT}");
    let args = ["-j3", "--plain", "exec", "bash", "-c", &code];
    let bar = format!("[{}{}]  66%  2/3 done", "#".repeat(12), "-".repeat(7));
    let (mut locale, mut console) = (gitter(&root, &args), gitter(&root, &args));
    locale.env("LC_ALL", "C");
    console.env("TERM", "linux");
    // Or where the configuration says so.
    let other = workspace("only-ascii");
    fs::create_dir(other.join(".gitter")).unwrap();
    fs::write(other.join(".gitter/config.toml"), "[display]\nunicode = false\n").unwrap();
    let texts = thread::scope(|scope| {
        let runs = [locale, console, gitter(&other, &args)];
        let runs =
            runs.map(|command| scope.spawn(|| written_after("2/3 done", &root, command, 80)));
        runs.map(|run| run.join().unwrap())
    });
    for text in texts {
        assert!(text.contains(&bar) && text.is_ascii(), "{text:?}");
    }
    fs::remove_dir_all(other).unwrap();
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn progress_has_the_color_of_how_much_is_done() {
    let root = workspace("colors");
    let code = format!("[ {{_name_}} != a ] || {WAIT}");
    let args = ["-j3", "--plain", "exec", "bash", "-c", &code];
    let run = |term: &str, depth: &str, no_color: bool, more: &[&str]| {
        let mut command = gitter(&root, &[more, &args].concat());
        command.env("TERM", term).env("COLORTERM", depth).env_remove("NO_COLOR");
        if no_color {
            command.env("NO_COLOR", "1");
        }
        let root = root.clone();
        thread::spawn(move || written_after("2/3 done, waiting for ./a", &root, command, 100))
    };
    let bar = format!("|{}{}|", "█".repeat(16), " ".repeat(8));
    // Two of three are done.
    let runs = [
        (run("xterm-256color", "truecolor", false, &[]), "\u{1b}[38;2;185;185;107m"),
        (run("xterm-256color", "", false, &[]), "\u{1b}[38;5;149m"),
        (run("xterm", "", false, &[]), "\u{1b}[33m"),
        (run("xterm", "truecolor", true, &[]), ""),
        (run("xterm", "truecolor", false, &["--color", "never"]), ""),
    ];
    for (run, color) in runs {
        let text = run.join().unwrap();
        let end = if color.is_empty() { "" } else { "\u{1b}[0m" };
        let expected = format!("{color}{bar}{end}  66%  2/3 done, waiting for ./a\u{1b}[K");
        // It is on a new line, or takes the place of the one before.
        let is_found =
            ["\n", "\r"].iter().any(|start| text.contains(&format!("{start}{expected}")));
        assert!(is_found, "{expected:?} {text:?}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn progress_never_wraps() {
    let root = workspace("narrow");
    let long = "a-repository-with-a-very-long-name-in-a-narrow-terminal";
    fs::rename(root.join("a"), root.join(long)).unwrap();
    let code = format!("[ {{_name_}} = b ] || {WAIT}");
    let args = ["-j3", "--plain", "exec", "bash", "-c", &code];
    let seen = " 33%  1/3 done, waiting for ...rminal";
    let text = written_after(seen, &root, gitter(&root, &args), 40);
    assert!(text.contains(seen), "{text:?}");
    assert!(text.split(['\r', '\n', '\u{1b}']).all(|part| part.len() < 40), "{text:?}");
    assert_eq!(screen(&text).trim(), "");
    fs::remove_dir_all(root).unwrap();
}

/// It would erase the end of the output, which has no line break.
#[test]
fn progress_never_erases_output() {
    let root = workspace("open-line");
    let code = "[ {_name_} != b ] || sleep 1.6; printf {_name_}";
    let text = written(gitter(&root, &["-j3", "--plain", "exec", "bash", "-c", code]), 80);
    // On a busy computer, there can be progress before `a` is printed.
    assert!(text.ends_with("abc"), "{text:?}");
    assert_eq!(screen(&text).trim_end(), "abc");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn progress_is_shown_while_all_results_are_hidden() {
    let root = workspace("hidden");
    let code = "[ {_name_} != b ] || sleep 1.6";
    let text = written(gitter(&root, &["--hide-empty", "exec", "bash", "-c", code]), 80);
    assert!(text.contains("waiting for ./b"), "{text:?}");
    assert_eq!(screen(&text).trim_end(), "3 repositories without output");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn progress_is_only_for_people() {
    let root = workspace("people");
    let bash = ["exec", "bash", "-c", "[ {_name_} != a ] || sleep 1.6; echo {_name_} is done"];
    let json = gitter(&root, &[&["--json", "-j3"], &bash[..]].concat());
    let mut dumb = gitter(&root, &[&["-j3"], &bash[..]].concat());
    dumb.env("TERM", "dumb");
    let json = thread::spawn(|| written(json, 80));
    assert!(!written(dumb, 80).contains("waiting"));
    assert!(!json.join().unwrap().contains("waiting"));
    let output = gitter(&root, &[&["-j3"], &bash[..]].concat()).output().unwrap();
    assert_eq!(String::from_utf8(output.stderr).unwrap(), "");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn progress_disappears_with_ctrl_c() {
    let root = workspace("interrupt");
    // The command needs some time to end, in which no new line may appear.
    let code = "trap 'sleep 1.5; exit' INT TERM; sleep 90 & wait";
    let args = ["-j3", "--plain", "exec", "bash", "-c", code];
    let (mut child, reader, written) = start(gitter(&root, &args), 80);
    let since = Instant::now();
    while !is_written(&written, "for ./a") {
        assert!(since.elapsed() < PATIENCE, "no progress");
        thread::sleep(Duration::from_millis(20));
    }
    // SAFETY: only sends a signal to the process that this test has started.
    unsafe { libc::kill(child.id() as i32, libc::SIGINT) };
    child.wait().unwrap();
    reader.join().unwrap();
    let text = text(&written);
    assert!(text.contains("0/3 done, waiting for ./a"), "{text:?}");
    assert!(!screen(&text).contains("waiting for"), "{text:?}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn progress_is_shown_while_it_fetches() {
    let root = workspace("fetch");
    for repo in ["a", "b"] {
        git(&root.join(repo), &["remote", "add", "origin", "ssh://example.invalid/x"]);
    }
    let mut command = gitter(&root, &["ls", "--fetch", "-t", "{_name_}"]);
    command.env("GIT_SSH_COMMAND", "sleep 1.6; false");
    let text = written(command, 80);
    assert!(text.contains("0/2 done, waiting for ./a"), "{text:?}");
    let screen = screen(&text);
    assert!(
        screen.starts_with("Fetching in 2 repositories ...\nwarning: ./a not fetched"),
        "{screen}"
    );
    assert!(screen.ends_with("\na\nb\nc\n") && !screen.contains("waiting"), "{screen}");
    fs::remove_dir_all(root).unwrap();
}
