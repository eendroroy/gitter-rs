//! Stops a command together with the programs that it started, such as the `ssh` of `git fetch`.

pub use system::{prepare, started, stop};

#[cfg(unix)]
mod system {
    use std::os::unix::process::CommandExt;
    use std::process::{Child, Command};
    use std::sync::atomic::{AtomicI32, Ordering};
    use std::sync::{Mutex, OnceLock};

    /// The process groups that run now; 0 is a free place. Commands beyond these still run and
    /// stop in time, but do not get signals passed on.
    static GROUPS: [AtomicI32; 1024] = [const { AtomicI32::new(0) }; 1024];
    static HANDLERS: OnceLock<()> = OnceLock::new();
    static PLACES: Mutex<()> = Mutex::new(());

    /// Gives the command a process group of its own, which its programs share.
    pub fn prepare(command: &mut Command) {
        HANDLERS.get_or_init(pass_signals_on);
        command.process_group(0);
    }

    /// Frees the place in `GROUPS` when the command has ended.
    pub struct Running(Option<&'static AtomicI32>);

    impl Drop for Running {
        fn drop(&mut self) {
            if let Some(place) = self.0 {
                place.store(0, Ordering::SeqCst);
            }
        }
    }

    pub fn started(child: &Child) -> Running {
        let _lock = PLACES.lock().expect("a worker panicked");
        let place = GROUPS.iter().find(|group| group.load(Ordering::SeqCst) == 0);
        if let Some(place) = place {
            place.store(child.id() as i32, Ordering::SeqCst);
        }
        Running(place)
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

    /// Ctrl-C goes to the group of gitter only, so the commands would go on without it.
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
        for group in &GROUPS {
            let group = group.load(Ordering::SeqCst);
            if group != 0 {
                // SAFETY: see `stop`.
                unsafe { libc::kill(-group, libc::SIGTERM) };
            }
        }
        // SAFETY: ends gitter the way the signal does by default, once this returns.
        unsafe {
            libc::signal(signal, libc::SIG_DFL);
            libc::raise(signal);
        }
    }
}

#[cfg(not(unix))]
mod system {
    use std::process::{Child, Command, Stdio};

    pub fn prepare(_: &mut Command) {}

    pub fn started(_: &Child) {}

    /// Programs without a window cannot be asked to end, so this is always by force.
    pub fn stop(child: &Child, _force: bool) {
        let _ = Command::new("taskkill")
            .args(["/T", "/F", "/PID", &child.id().to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}
