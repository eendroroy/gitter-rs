use super::accepted::Accepted;
use super::limit::Limit;
use super::stop::{start, stop};
use crate::style::reason;
use std::collections::BTreeMap;
use std::io::{self, Read, Write};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq)]
enum Stream {
    Stdout,
    Stderr,
}

/// A command that has ended, with what it printed.
pub struct Finished {
    pub status: io::Result<ExitStatus>,
    /// In the order in which it arrived, to keep errors next to the output they belong to.
    output: Vec<(Stream, Vec<u8>)>,
}

impl Finished {
    /// Whether both have printed the same. As bytes, since text could make different ones equal, and
    /// each stream on its own, since the order in which they arrive can vary.
    pub fn has_same_output(&self, other: &Finished) -> bool {
        [Stream::Stdout, Stream::Stderr]
            .into_iter()
            .all(|stream| self.bytes(stream).eq(other.bytes(stream)))
    }

    /// Standard output and standard error on their own. Bytes that are not UTF-8 are replaced.
    pub fn texts(&self) -> (String, String) {
        let text = |stream| {
            let bytes: Vec<u8> = self.bytes(stream).copied().collect();
            String::from_utf8_lossy(&bytes).into_owned()
        };
        (text(Stream::Stdout), text(Stream::Stderr))
    }

    fn bytes(&self, stream: Stream) -> impl Iterator<Item = &u8> {
        self.output
            .iter()
            .filter(move |(from, _)| *from == stream)
            .flat_map(|(_, bytes)| bytes)
    }

    /// Whether nothing was printed, not even a space.
    pub fn is_empty(&self) -> bool {
        self.output.iter().all(|(_, bytes)| bytes.is_empty())
    }

    /// Whether the output leaves the cursor at the start of a line.
    pub fn ends_line(&self) -> bool {
        self.output.last().is_none_or(|(_, bytes)| bytes.ends_with(b"\n"))
    }

    /// Passes the output on unchanged, each part to the stream it was written to.
    pub fn print(&self) -> io::Result<()> {
        for (stream, bytes) in &self.output {
            match stream {
                Stream::Stdout => {
                    let mut stdout = io::stdout().lock();
                    stdout.write_all(bytes)?;
                    stdout.flush()?;
                }
                Stream::Stderr => io::stderr().write_all(bytes)?,
            }
        }
        Ok(())
    }
}

/// Why a command counts as failed, or `None` if it does not.
pub fn problem(status: &io::Result<ExitStatus>, accepted: Accepted) -> Option<String> {
    match status {
        Ok(status) if accepted.has(*status) => None,
        // `exit status: 1` or `signal: 9 (SIGKILL)`
        Ok(status) => Some(status.to_string().replacen(": ", " ", 1)),
        Err(e) if e.kind() == io::ErrorKind::TimedOut => Some(e.to_string()),
        Err(e) => Some(format!("not started: {}", reason(e))),
    }
}

/// What happens while commands run.
pub enum Event {
    /// The command at this position has ended.
    Ended(usize, Finished),
    /// It takes a while. So many have `ended`, and the one at `index` comes next. Again after each
    /// change, so that this can always be the last thing to see.
    Waits { ended: usize, index: usize },
}

/// How long it takes until there is progress. Quick commands need none.
const DELAY: Duration = Duration::from_secs(1);

/// Runs `jobs` commands at a time. `on` gets them in their original order, each one as soon as it
/// and all before it have ended. No more are started once `ends_all` is true for one.
pub fn run_parallel(
    commands: Vec<Command>,
    jobs: usize,
    ends_all: impl Fn(&io::Result<ExitStatus>) -> bool + Sync,
    limit: Option<Limit>,
    mut on: impl FnMut(Event),
) {
    let total = commands.len();
    let queue = Mutex::new(commands.into_iter().enumerate());
    let stopped = AtomicBool::new(false);
    let next = || {
        let mut queue = queue.lock().expect("nothing panics while it has the lock");
        if stopped.load(Ordering::SeqCst) { None } else { queue.next() }
    };
    let run = |command| {
        let finished = run_captured(command, limit);
        if ends_all(&finished.status) {
            stopped.store(true, Ordering::SeqCst);
        }
        finished
    };
    let (next, run) = (&next, &run);
    let (sender, receiver) = mpsc::channel();

    thread::scope(|scope| {
        for _ in 0..jobs {
            let sender = sender.clone();
            scope.spawn(move || {
                while let Some((index, command)) = next() {
                    // Nobody listens any more if `on` has crashed: do not go on without it.
                    if sender.send((index, run(command))).is_err() {
                        break;
                    }
                }
            });
        }
        drop(sender);

        let mut waiting = BTreeMap::new();
        let mut index = 0;
        let start = Instant::now();
        let mut is_quick = true;
        loop {
            let received = if is_quick {
                receiver.recv_timeout(DELAY.saturating_sub(start.elapsed()))
            } else {
                receiver.recv().map_err(|_| RecvTimeoutError::Disconnected)
            };
            match received {
                Ok((finished_index, finished)) => {
                    waiting.insert(finished_index, finished);
                    while let Some(finished) = waiting.remove(&index) {
                        on(Event::Ended(index, finished));
                        index += 1;
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            is_quick = is_quick && start.elapsed() < DELAY;
            if !is_quick && index < total {
                on(Event::Waits {
                    ended: index + waiting.len(),
                    index,
                });
            }
        }
    });
}

/// How long a command that was asked to end has for it, and then its output to end.
const GRACE: Duration = Duration::from_secs(2);

/// Without input: several commands cannot share it.
fn run_captured(mut command: Command, limit: Option<Limit>) -> Finished {
    command.stdin(Stdio::null()).stderr(Stdio::piped());
    let (mut child, _running) = match start(&mut command, limit.is_some()) {
        Ok(started) => started,
        Err(e) => {
            return Finished {
                status: Err(e),
                output: Vec::new(),
            };
        }
    };
    let (sender, receiver) = mpsc::channel();
    let (stdout, stderr) = (child.stdout.take(), child.stderr.take());
    // Both are read at the same time, as a command blocks when either pipe is full. The threads end
    // with the pipes, which a program in the background can keep open: not waited for after a limit.
    let errors = sender.clone();
    thread::spawn(move || forward(stdout, Stream::Stdout, sender));
    thread::spawn(move || forward(stderr, Stream::Stderr, errors));

    let mut output = Vec::new();
    let Some(limit) = limit else {
        output.extend(receiver);
        return Finished { status: child.wait(), output };
    };
    let mut deadline = Instant::now() + limit.0;
    // First asked to end, then forced to, and then given up.
    let mut steps = [false, true].into_iter();
    let mut stopped = false;
    let mut open = true;
    let status = loop {
        if Instant::now() >= deadline {
            stopped = true;
            let Some(force) = steps.next() else { break child.try_wait() };
            stop(&child, force);
            deadline = Instant::now() + GRACE;
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if open {
            match receiver.recv_timeout(left) {
                Ok(part) => output.push(part),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => open = false,
            }
            continue;
        }
        match child.try_wait() {
            Ok(None) => thread::sleep(left.min(Duration::from_millis(10))),
            ended => break ended,
        }
    };
    let status = match status {
        Ok(Some(status)) if !stopped => Ok(status),
        Err(e) => Err(e),
        _ => Err(io::Error::new(io::ErrorKind::TimedOut, format!("stopped after {limit}"))),
    };
    Finished { status, output }
}

fn forward(source: Option<impl Read>, stream: Stream, sender: mpsc::Sender<(Stream, Vec<u8>)>) {
    let Some(mut source) = source else {
        return;
    };
    let mut buffer = [0; 8192];
    loop {
        match source.read(&mut buffer) {
            Ok(0) => return,
            Ok(length) => {
                let _ = sender.send((stream, buffer[..length].to_vec()));
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => return,
        }
    }
}
