use assert_cmd::cargo::cargo_bin;
use criterion::{Criterion, criterion_group, criterion_main};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Fixed, so that numbers can be compared.
const REPOS: usize = 50;

/// Makes git behave the same regardless of the settings of whoever runs this.
const GIT_ENV: [(&str, &str); 11] = [
    ("GIT_CONFIG_COUNT", "4"),
    ("GIT_CONFIG_KEY_0", "safe.bareRepository"),
    ("GIT_CONFIG_VALUE_0", "all"),
    ("GIT_CONFIG_KEY_1", "user.name"),
    ("GIT_CONFIG_VALUE_1", "bench"),
    ("GIT_CONFIG_KEY_2", "user.email"),
    ("GIT_CONFIG_VALUE_2", "bench@example.com"),
    ("GIT_CONFIG_KEY_3", "commit.gpgsign"),
    ("GIT_CONFIG_VALUE_3", "false"),
    ("GIT_AUTHOR_DATE", "2026-01-01T00:00:00Z"),
    ("GIT_COMMITTER_DATE", "2026-01-01T00:00:00Z"),
];

/// A new temporary directory with the repositories in `ws`. It is deleted at the end, also after a
/// failure.
struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("gitter-bench-{}", std::process::id()));
        // Fails if it exists, so nothing is ever replaced.
        fs::create_dir(&root).expect("cannot create the directory of the benchmark");
        let fixture = Fixture { root };
        (0..REPOS).for_each(|index| fixture.add_repo(index));

        let found = fixture.gitter(&["list", "-t", "{_repo_}"]).stdout;
        let found = String::from_utf8_lossy(&found).lines().count();
        assert_eq!(found, REPOS, "gitter does not find all repositories");
        fixture
    }

    fn workspace(&self) -> PathBuf {
        self.root.join("ws")
    }

    /// Ten in each group. The first is bare, the second has no commits, and half of the others are
    /// on a branch of their own.
    fn add_repo(&self, index: usize) {
        let dir = self.workspace().join(format!("group_{}/repo_{index:02}", index / 10));
        fs::create_dir_all(&dir).expect("cannot create the directory of a repository");
        let git = |args: &[&str]| {
            run(Command::new("git").current_dir(&dir).envs(GIT_ENV).args(args));
        };
        match index {
            0 => return git(&["init", "-q", "--bare", "-b", "main"]),
            1 => return git(&["init", "-q", "-b", "main"]),
            _ => git(&["init", "-q", "-b", "main"]),
        }
        write(&dir.join("main.rs"), "fn main() {}\n");
        git(&["add", "."]);
        git(&["commit", "-q", "-m", "Add main"]);
        if index % 2 == 1 {
            git(&["checkout", "-q", "-b", "feature"]);
        }
    }

    /// Without the configuration files of the user, and of the project in the current directory.
    fn gitter(&self, args: &[&str]) -> Output {
        run(Command::new(cargo_bin("gitter"))
            .current_dir(self.workspace())
            .envs(GIT_ENV)
            .env("XDG_CONFIG_HOME", self.root.join("config"))
            .env("XDG_STATE_HOME", self.root.join("state"))
            .args(args))
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn write(file: &Path, text: &str) {
    fs::write(file, text).expect("cannot write a file of a repository");
}

/// Stops the benchmark if the command fails, as the numbers would mean nothing.
fn run(command: &mut Command) -> Output {
    let output = command.output().expect("cannot start a command of the benchmark");
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{command:?} failed: {errors}");
    output
}

fn bench_repository_commands(c: &mut Criterion) {
    let fixture = Fixture::new();
    let mut bench = |name: &str, args: &[&str]| {
        c.bench_function(name, |b| b.iter(|| fixture.gitter(args)));
    };
    bench("list", &["list"]);
    // Not `HEAD`, which fails in the repository without commits.
    bench("git_rev_parse", &["git", "--plain", "rev-parse", "--git-dir"]);
    bench("exec_echo", &["exec", "--plain", "-q", "echo", "ok"]);
}

criterion_group!(benches, bench_repository_commands);
criterion_main!(benches);
