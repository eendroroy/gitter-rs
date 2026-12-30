//! Which programs run on this computer, to find those that commands have started.

use std::collections::HashSet;
use std::fs;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Process {
    pub id: i32,
    parent: i32,
    pub group: i32,
    /// Another process can get the same ID later, but then it has another time.
    started: String,
}

impl Process {
    /// One that `gitter` itself has started, if the system does not tell more about it.
    pub fn command(id: i32, group: i32) -> Self {
        Process {
            id,
            parent: std::process::id() as i32,
            group,
            started: String::new(),
        }
    }
}

/// All that run now, without those that have ended and only wait for their parent to notice. `None`
/// if the system does not tell, for example in a sandbox.
pub fn running() -> Option<Vec<Process>> {
    let all = if cfg!(target_os = "linux") {
        from_proc(Path::new("/proc"))
    } else {
        from_ps()
    };
    // A list without `gitter` itself is not complete.
    let own = std::process::id() as i32;
    all.filter(|all| all.iter().any(|process| process.id == own))
}

fn from_proc(directory: &Path) -> Option<Vec<Process>> {
    // One that ends in the meantime has no file any more.
    let stat = |entry: fs::DirEntry| fs::read(entry.path().join("stat")).ok();
    let files = fs::read_dir(directory).ok()?.flatten().filter_map(stat);
    Some(files.filter_map(|text| parse_stat(&String::from_utf8_lossy(&text))).collect())
}

/// Reads `/proc/<ID>/stat`. The name of the program is in parentheses, and can have some itself.
fn parse_stat(text: &str) -> Option<Process> {
    let (start, rest) = text.rsplit_once(')')?;
    let mut fields = rest.split_whitespace();
    let state = fields.next()?;
    let process = Process {
        id: start.split_whitespace().next()?.parse().ok()?,
        parent: fields.next()?.parse().ok()?,
        group: fields.next()?.parse().ok()?,
        started: fields.nth(16)?.to_string(),
    };
    (!state.starts_with(['Z', 'X'])).then_some(process)
}

fn from_ps() -> Option<Vec<Process>> {
    // With its path: for each directory of `PATH` without it, macOS starts a copy of gitter that ends
    // at once, and the next list could still have it.
    let mut ps = Command::new("/bin/ps");
    for column in ["pid=", "ppid=", "pgid=", "stat=", "lstart="] {
        ps.args(["-o", column]);
    }
    // In a group of its own, as another Ctrl-C would end it too.
    ps.arg("-A").env("LC_ALL", "C").process_group(0);
    let child = ps
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let id = child.id() as i32;
    let output = child.wait_with_output().ok().filter(|output| output.status.success())?;
    let text = String::from_utf8_lossy(&output.stdout);
    Some(text.lines().filter_map(parse_ps).filter(|process| process.id != id).collect())
}

fn parse_ps(line: &str) -> Option<Process> {
    let mut fields = line.split_whitespace();
    let mut number = || fields.next()?.parse().ok();
    let (id, parent, group) = (number()?, number()?, number()?);
    let state = fields.next()?;
    let started = fields.collect::<Vec<_>>().join(" ");
    (!state.starts_with('Z')).then_some(Process { id, parent, group, started })
}

/// Those of `all` that the process `own` has started, directly or not. Without its parent, a process
/// can only be found if it was `known` before, or by the group of another one.
pub fn started_by(own: i32, all: &[Process], known: &HashSet<Process>) -> Vec<Process> {
    let own_group = all.iter().find(|process| process.id == own).map(|process| process.group);
    // The parent changes when that one ends.
    let is_known = |process: &Process| {
        known.iter().any(|was| (was.id, &was.started) == (process.id, &process.started))
    };
    let mut ids = HashSet::from([own]);
    let mut groups = HashSet::new();
    let mut found = Vec::new();
    loop {
        let before = found.len();
        for process in all.iter().filter(|process| process.id > 1) {
            let is_below = ids.contains(&process.parent)
                || groups.contains(&process.group)
                || is_known(process);
            if is_below && ids.insert(process.id) {
                // Others than `gitter` and its commands can be in the group of `gitter`.
                if process.group == process.id && Some(process.group) != own_group {
                    groups.insert(process.group);
                }
                found.push(process.clone());
            }
        }
        if found.len() == before {
            return found;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn process(id: i32, parent: i32, group: i32) -> Process {
        Process {
            id,
            parent,
            group,
            started: "1".to_string(),
        }
    }

    #[test]
    fn both_formats_are_read() {
        let stat = "12 (a) b (c)) S 3 4 5 0 -1 1 2 3 4 5 6 7 8 9 20 0 1 0 777 100";
        let expected = Process {
            id: 12,
            parent: 3,
            group: 4,
            started: "777".to_string(),
        };
        assert_eq!(parse_stat(stat), Some(expected));
        assert_eq!(parse_stat(&stat.replace(") S", ") Z")), None);
        assert_eq!(parse_stat(""), None);

        let ps = "   12     3     4 Ss+  Wed Dec 30 10:00:00 2026    ";
        let started = "Wed Dec 30 10:00:00 2026".to_string();
        assert_eq!(
            parse_ps(ps),
            Some(Process {
                id: 12,
                parent: 3,
                group: 4,
                started
            })
        );
        assert_eq!(parse_ps(&ps.replace("Ss+", "Z  ")), None);
    }

    #[test]
    fn this_test_is_running() {
        let id = std::process::id() as i32;
        assert!(running().unwrap().iter().any(|process| process.id == id));
    }

    #[test]
    fn only_what_a_process_has_started_is_found() {
        let all = [
            process(1, 0, 1),
            process(10, 1, 10),  // The shell
            process(20, 10, 20), // gitter
            process(21, 10, 20), // `less`, in the same pipe
            process(32, 31, 20), // Listed before its parent
            process(31, 20, 20),
            process(40, 20, 40), // With a group of its own
            process(41, 1, 40),  // Its parent has ended
            process(50, 1, 20),  // Not known where it comes from
        ];
        let ids = |known: &[Process]| {
            let found = started_by(20, &all, &known.iter().cloned().collect());
            let mut ids: Vec<_> = found.iter().map(|process| process.id).collect();
            ids.sort();
            ids
        };
        assert_eq!(ids(&[]), [31, 32, 40, 41]);
        assert_eq!(ids(&[process(50, 31, 20)]), [31, 32, 40, 41, 50]);
        let reused = Process {
            started: "0".to_string(),
            ..process(50, 31, 20)
        };
        assert_eq!(ids(&[reused]), [31, 32, 40, 41]);
    }
}
