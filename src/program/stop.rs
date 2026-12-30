//! Stops a command together with the programs that it started, such as the `ssh` of `git fetch`.

pub use system::{end_all, start, stop};

#[cfg(unix)]
mod system {
    use std::io;
    use std::os::unix::process::CommandExt;
    use std::process::{Child, Command};
    use std::sync::atomic::{AtomicI32, Ordering};
    use std::sync::{Mutex, OnceLock};

    /// What runs now, as `kill` takes it: a process, or a process group as a negative number. 0 is a
    /// free place. Commands beyond these still run and stop in time, but do not get signals passed on.
    static RUNNING: [AtomicI32; 1024] = [const { AtomicI32::new(0) }; 1024];
    static HANDLERS: OnceLock<()> = OnceLock::new();
    static PLACES: Mutex<()> = Mutex::new(());

    /// Frees the place in `RUNNING` when the command has ended.
    pub struct Running(Option<&'static AtomicI32>);

    impl Drop for Running {
        fn drop(&mut self) {
            if let Some(place) = self.0 {
                place.store(0, Ordering::SeqCst);
            }
        }
    }

    /// Starts a command that ends if a signal ends gitter. With `own_group`, it gets a process group,
    /// which the programs that it starts share, so they end too. `stop` needs that, but then none of
    /// them can ask for something on the terminal.
    pub fn start(command: &mut Command, own_group: bool) -> io::Result<(Child, Running)> {
        HANDLERS.get_or_init(pass_signals_on);
        if own_group {
            command.process_group(0);
        }
        // Locked until the command has its place, so that `end_all` does not miss it.
        let _lock = PLACES.lock().expect("nothing panics while it has the lock");
        let child = command.spawn()?;
        let id = child.id() as i32;
        let place = RUNNING.iter().find(|place| place.load(Ordering::SeqCst) == 0);
        if let Some(place) = place {
            place.store(if own_group { -id } else { id }, Ordering::SeqCst);
        }
        Ok((child, Running(place)))
    }

    /// Asks all commands to end, and lets no more start. Only for right before `gitter` exits.
    pub fn end_all() {
        std::mem::forget(PLACES.lock());
        ask_all_to_end(libc::SIGTERM);
    }

    /// Because of `signal`. Also called in a signal handler.
    fn ask_all_to_end(signal: libc::c_int) {
        for place in &RUNNING {
            let id = place.load(Ordering::SeqCst);
            let signal = match signal {
                _ if id == 0 => continue,
                // Commands in the group of gitter already have it from the terminal, and a second
                // one could keep them from cleaning up.
                libc::SIGINT if id > 0 => continue,
                // Which `nohup` can ignore.
                libc::SIGHUP if id > 0 => libc::SIGHUP,
                _ => libc::SIGTERM,
            };
            // SAFETY: only sends a signal, which is allowed in a signal handler.
            unsafe { libc::kill(id, signal) };
        }
    }

    /// Asks the command to end, which lets git remove its lock files, or ends it by force.
    pub fn stop(child: &Child, force: bool) {
        let signal = if force { libc::SIGKILL } else { libc::SIGTERM };
        // SAFETY: only sends signals. The group exists as long as one of its processes does.
        unsafe {
            libc::kill(-(child.id() as i32), signal);
            // One that waits for the terminal is stopped, and gets the signal only once it goes on.
            libc::kill(-(child.id() as i32), libc::SIGCONT);
        }
    }

    /// `kill` ends only gitter, and Ctrl-C only its group, so commands would go on without it.
    fn pass_signals_on() {
        for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP, libc::SIGPIPE] {
            let handler = pass_on as extern "C" fn(libc::c_int);
            // SAFETY: `pass_on` calls only functions that are allowed in a signal handler.
            unsafe {
                if libc::signal(signal, handler as libc::sighandler_t) == libc::SIG_IGN {
                    // As with `nohup`.
                    libc::signal(signal, libc::SIG_IGN);
                }
            }
        }
    }

    extern "C" fn pass_on(signal: libc::c_int) {
        ask_all_to_end(signal);
        // SAFETY: ends gitter the way the signal does by default, once this returns.
        unsafe {
            libc::signal(signal, libc::SIG_DFL);
            libc::raise(signal);
        }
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
