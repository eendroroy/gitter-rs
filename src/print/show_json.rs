use crate::contract::{Run, Show, State};
use crate::println;
use crate::program::Finished;
use crate::workspace::repositories::Repositories;
use anstream::adapter::strip_str;
use serde_json::{Value, json};

/// For `--json`: the results are one array, and nothing else is printed. It has an entry for each
/// repository, also for those that `--fail-fast` skipped. Those that are `unreadable` are at the
/// end.
pub struct ShowJson<'a> {
    repos: &'a Repositories,
    dry_run: bool,
    quiet: bool,
    /// By the position of the repository.
    finished: Vec<Option<Finished>>,
}

impl<'a> ShowJson<'a> {
    pub fn new(repos: &'a Repositories, dry_run: bool, quiet: bool) -> Self {
        let finished = repos.props.iter().map(|_| None).collect();
        ShowJson {
            repos,
            dry_run,
            quiet,
            finished,
        }
    }

    fn entry(&self, index: usize, run: &Run) -> Value {
        let finished = self.finished[index].as_ref();
        let code = finished.and_then(|finished| finished.status.as_ref().ok()?.code());
        let (stdout, stderr) = finished.map(Finished::texts).unzip();
        let error = match &run.state {
            State::Skipped if !self.dry_run => Some("skipped"),
            // An exit status says enough by itself.
            State::Failed(problem) if code.is_none() => Some(problem.as_str()),
            _ => None,
        };
        json!({
            "path": self.repos.props[index].json_path(),
            "command": strip_str(&run.shown).to_string(), // it is in color
            "status": code,
            "error": error,
            "stdout": stdout.filter(|_| !self.quiet),
            "stderr": stderr,
        })
    }
}

impl Show for ShowJson<'_> {
    fn header(&mut self, _index: usize, _shown: &str) {}

    fn output(&mut self, index: usize, finished: Finished) {
        self.finished[index] = Some(finished);
    }

    fn waits(&mut self, _ended: usize, _index: usize) {}

    fn end(&mut self, runs: &[Run]) {
        let entries = runs.iter().enumerate().map(|(index, run)| self.entry(index, run));
        let unreadable = self.repos.unreadable.iter().map(|failure| {
            json!({
                "path": failure.props.json_path(),
                "command": null, // its placeholders have no values
                "status": null,
                "error": failure.reason,
                "stdout": null,
                "stderr": null,
            })
        });
        println!("{:#}", entries.chain(unreadable).collect::<Value>());
    }
}
