use std::collections::BTreeMap;
use std::io::{self, Read, Write};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, mpsc};
use std::thread;

#[derive(Clone, Copy)]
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
    fn failed(&self) -> bool {
        !self.status.as_ref().is_ok_and(ExitStatus::success)
    }

    /// Standard output and standard error on their own. Bytes that are not UTF-8 are replaced.
    pub fn texts(&self) -> (String, String) {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        for (stream, bytes) in &self.output {
            match stream {
                Stream::Stdout => stdout.extend(bytes),
                Stream::Stderr => stderr.extend(bytes),
            }
        }
        let text = |bytes: Vec<u8>| String::from_utf8_lossy(&bytes).into_owned();
        (text(stdout), text(stderr))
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

/// Runs `jobs` commands at a time. `done` gets them in their original order, each one as soon as
/// it and all before it have ended. With `fail_fast`, no more are started once one has failed.
pub fn run_parallel(
    commands: Vec<Command>,
    jobs: usize,
    fail_fast: bool,
    mut done: impl FnMut(usize, Finished),
) {
    let queue = Mutex::new(commands.into_iter().enumerate());
    let stop = AtomicBool::new(false);
    let next = || {
        let mut queue = queue.lock().expect("a worker panicked");
        if stop.load(Ordering::SeqCst) { None } else { queue.next() }
    };
    let run = |command| {
        let finished = run_captured(command);
        if fail_fast && finished.failed() {
            stop.store(true, Ordering::SeqCst);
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
                    let _ = sender.send((index, run(command)));
                }
            });
        }
        drop(sender);

        let mut waiting = BTreeMap::new();
        let mut index = 0;
        for (finished_index, finished) in receiver {
            waiting.insert(finished_index, finished);
            while let Some(finished) = waiting.remove(&index) {
                done(index, finished);
                index += 1;
            }
        }
    });
}

/// Without input: several commands cannot share it.
fn run_captured(mut command: Command) -> Finished {
    let child = command.stdin(Stdio::null()).stderr(Stdio::piped()).spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(e) => {
            return Finished {
                status: Err(e),
                output: Vec::new(),
            };
        }
    };
    let (sender, receiver) = mpsc::channel();
    let (stdout, stderr) = (child.stdout.take(), child.stderr.take());
    // Both are read at the same time, as a command blocks when either pipe is full.
    let output = thread::scope(|scope| {
        let errors = sender.clone();
        scope.spawn(move || forward(stdout, Stream::Stdout, sender));
        scope.spawn(move || forward(stderr, Stream::Stderr, errors));
        receiver.into_iter().collect()
    });
    Finished { status: child.wait(), output }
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
