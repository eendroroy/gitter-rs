//! Stops a command together with the programs that it started, such as the `ssh` of `git fetch`. If
//! `gitter` has to end, it stops all of them first, so that nothing goes on without it.

pub use system::{end_all, start, stop};

#[cfg(unix)]
mod system {
    use crate::eprintln;
    use crate::program::processes::{running, started_by};
    use std::collections::HashSet;
    use std::io::{self, Read};
    use std::os::fd::IntoRawFd;
    use std::os::unix::process::CommandExt;
    use std::process::{Child, Command};
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering::SeqCst};
    use std::thread;
    use std::time::{Duration, Instant};

    /// Set as soon as `gitter` has to end. From then on, no command starts.
    static ENDING: AtomicBool = AtomicBool::new(false);
    /// Whether a thread already ends the commands.
    static CLAIMED: AtomicBool = AtomicBool::new(false);
    /// How often Ctrl-C was pressed.
    static INTERRUPTS: AtomicUsize = AtomicUsize::new(0);
    /// Where the signal handler writes the number of the signal.
    static SIGNALS: AtomicI32 = AtomicI32::new(-1);
    /// Locked while a command starts, and for good once `gitter` ends. Has whether signals are watched.
    static STARTING: Mutex<bool> = Mutex::new(false);

    /// How long programs have to clean up after Ctrl-C. Some need it, such as those that stop
    /// containers. Who does not want to wait presses it again.
    const AFTER_INTERRUPT: Duration = Duration::from_secs(10);
    /// How long they have after another signal. Whoever sends one often waits only 10 seconds.
    const AFTER_SIGNAL: Duration = Duration::from_secs(5);
    /// When to say what `gitter` waits for.
    const SILENT: Duration = Duration::from_secs(1);

    /// Belongs to a command that runs.
    pub struct Running;

    impl Drop for Running {
        /// If `gitter` ends, its results do not matter any more, and nothing must follow.
        fn drop(&mut self) {
            if ENDING.load(SeqCst) {
                wait_for_the_end();
            }
        }
    }

    /// Starts a command that ends if a signal ends gitter. With `own_group`, it gets a process group,
    /// which the programs that it starts share. `stop` needs that, but then none of them can ask for
    /// something on the terminal.
    pub fn start(command: &mut Command, own_group: bool) -> io::Result<(Child, Running)> {
        if own_group {
            command.process_group(0);
        }
        let mut watches = STARTING.lock().expect("nothing panics while it has the lock");
        if ENDING.load(SeqCst) {
            drop(watches);
            wait_for_the_end();
        }
        if !*watches {
            watch_signals()?;
            *watches = true;
        }
        Ok((command.spawn()?, Running))
    }

    /// Ends all commands, and lets no more start. Only for right before `gitter` exits.
    pub fn end_all() {
        ENDING.store(true, SeqCst);
        if CLAIMED.swap(true, SeqCst) {
            wait_for_the_end();
        }
        end_commands(libc::SIGTERM);
    }

    /// Another thread ends `gitter`.
    fn wait_for_the_end() -> ! {
        loop {
            thread::park();
        }
    }

    /// Asks the command to end, which lets git remove its lock files, or ends it by force.
    pub fn stop(child: &Child, force: bool) {
        let signal = if force { libc::SIGKILL } else { libc::SIGTERM };
        send(-(child.id() as i32), signal);
    }

    /// To a process, or to a process group as a negative number, which exists as long as one of its
    /// processes does.
    fn send(id: i32, signal: libc::c_int) {
        // SAFETY: only sends signals.
        unsafe {
            libc::kill(id, signal);
            // One that waits for the terminal is stopped, and gets the signal only once it goes on.
            libc::kill(id, libc::SIGCONT);
        }
    }

    /// Ends everything that `gitter` has started: asks first, and then forces. Returns when nothing is
    /// left. A program that a command has left in the background on purpose is not found any more once
    /// that command has ended.
    fn end_commands(signal: libc::c_int) {
        let watches = STARTING.lock().expect("nothing panics while it has the lock");
        if !*watches {
            return; // Nothing was ever started.
        }
        std::mem::forget(watches);
        // SAFETY: only changes what happens with a signal. A message must not end this thread.
        unsafe { libc::signal(libc::SIGPIPE, libc::SIG_IGN) };

        let interrupted = matches!(signal, libc::SIGINT | libc::SIGQUIT);
        let force = (libc::SIGKILL, AFTER_SIGNAL);
        let ask = (libc::SIGTERM, AFTER_SIGNAL);
        let steps = match signal {
            _ if interrupted => vec![(signal, AFTER_INTERRUPT), ask, force],
            // Which `nohup` can ignore.
            libc::SIGHUP => vec![(signal, AFTER_SIGNAL), ask, force],
            _ => vec![ask, force],
        };
        // SAFETY: only returns a number.
        let own_group = unsafe { libc::getpgrp() };
        let mut known = HashSet::new();
        for (signal, time) in steps {
            let (since, interrupts) = (Instant::now(), INTERRUPTS.load(SeqCst));
            let mut has_signal = HashSet::new();
            let mut is_silent = interrupted;
            while since.elapsed() < time && INTERRUPTS.load(SeqCst) == interrupts {
                let Some(all) = running() else { return };
                let left = started_by(std::process::id() as i32, &all, &known);
                if left.is_empty() {
                    return;
                }
                for process in &left {
                    if !has_signal.insert(process.id) {
                        continue;
                    }
                    match signal {
                        // Those in the group of gitter already have it from the terminal, and a second
                        // one could keep them from cleaning up.
                        libc::SIGINT | libc::SIGQUIT if process.group == own_group => {}
                        libc::SIGINT | libc::SIGQUIT => send(process.id, libc::SIGTERM),
                        _ => send(process.id, signal),
                    }
                }
                if is_silent && since.elapsed() > SILENT {
                    is_silent = false;
                    let count = left.len();
                    let word = if count == 1 { "program" } else { "programs" };
                    eprintln!("Waiting for {count} {word} to end. Ctrl-C again stops them now.");
                }
                known.extend(left);
                thread::sleep(Duration::from_millis(20));
            }
        }
    }

    /// `kill` ends only gitter, and Ctrl-C only its group, so commands would go on without it.
    fn watch_signals() -> io::Result<()> {
        let (mut reader, writer) = io::pipe()?;
        SIGNALS.store(writer.into_raw_fd(), SeqCst);
        thread::Builder::new().spawn(move || {
            let mut signal = [0];
            while reader.read_exact(&mut signal).is_ok() {
                // Otherwise, `end_all` is at work, and `gitter` exits after that.
                if !CLAIMED.swap(true, SeqCst) {
                    end_commands(signal[0].into());
                    end_by(signal[0].into());
                }
            }
        })?;
        let signals = [libc::SIGINT, libc::SIGQUIT, libc::SIGTERM, libc::SIGHUP, libc::SIGPIPE];
        for signal in signals {
            let handler = note as extern "C" fn(libc::c_int);
            // SAFETY: `note` calls only functions that are allowed in a signal handler.
            unsafe {
                if libc::signal(signal, handler as libc::sighandler_t) == libc::SIG_IGN {
                    // As with `nohup`.
                    libc::signal(signal, libc::SIG_IGN);
                }
            }
        }
        Ok(())
    }

    /// A signal handler may do almost nothing, so this only wakes the thread that ends the commands.
    extern "C" fn note(signal: libc::c_int) {
        ENDING.store(true, SeqCst);
        if matches!(signal, libc::SIGINT | libc::SIGQUIT) {
            INTERRUPTS.fetch_add(1, SeqCst);
        }
        let number = signal as u8;
        // SAFETY: writes one byte that exists, to a pipe that is never closed. Both functions are
        // allowed in a signal handler.
        unsafe {
            libc::write(SIGNALS.load(SeqCst), (&raw const number).cast(), 1);
            // Nobody reads the output, so the thread that prints it must not go on.
            if signal == libc::SIGPIPE {
                loop {
                    libc::pause();
                }
            }
        }
    }

    /// Ends gitter the way the signal does by default, so that others see why.
    fn end_by(signal: libc::c_int) -> ! {
        // SAFETY: only sends a signal to gitter itself.
        unsafe {
            libc::signal(signal, libc::SIG_DFL);
            libc::kill(libc::getpid(), signal);
        }
        wait_for_the_end()
    }
}

#[cfg(not(unix))]
mod system {
    use std::io;
    use std::process::{Child, Command, Stdio};
    use std::sync::Mutex;

    static RUNNING: Mutex<Vec<u32>> = Mutex::new(Vec::new());

    /// Removes the command from `RUNNING` when it has ended.
    pub struct Running(u32);

    impl Drop for Running {
        fn drop(&mut self) {
            if let Ok(mut running) = RUNNING.lock() {
                running.retain(|id| *id != self.0);
            }
        }
    }

    pub fn start(command: &mut Command, _own_group: bool) -> io::Result<(Child, Running)> {
        // Locked until the command is in the list, so that `end_all` does not miss it.
        let mut running = RUNNING.lock().expect("nothing panics while it has the lock");
        let child = command.spawn()?;
        let id = child.id();
        running.push(id);
        Ok((child, Running(id)))
    }

    /// Ends all commands, and lets no more start. Only for right before `gitter` exits.
    pub fn end_all() {
        let Ok(running) = RUNNING.lock() else { return };
        running.iter().for_each(|id| end(*id));
        std::mem::forget(running);
    }

    pub fn stop(child: &Child, _force: bool) {
        end(child.id());
    }

    /// Programs without a window cannot be asked to end, so this is always by force.
    fn end(id: u32) {
        let _ = Command::new("taskkill")
            .args(["/T", "/F", "/PID", &id.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}
