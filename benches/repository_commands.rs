use assert_cmd::cargo::cargo_bin;
use criterion::{criterion_group, criterion_main, Criterion};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

const GIT_TEST_ENV: [(&str, &str); 3] = [
    ("GIT_CONFIG_COUNT", "1"),
    ("GIT_CONFIG_KEY_0", "safe.bareRepository"),
    ("GIT_CONFIG_VALUE_0", "all"),
];

static FIXTURES_READY: OnceLock<()> = OnceLock::new();

fn ensure_fixtures() {
    FIXTURES_READY.get_or_init(|| {
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/create_test_repos.sh");
        let status = Command::new("bash")
            .arg(script)
            .envs(GIT_TEST_ENV)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("unable to run fixture script");
        assert!(status.success(), "fixture script failed");
    });
}

fn run_gitter(args: &[&str]) {
    ensure_fixtures();

    let status = Command::new(cargo_bin("gitter"))
        .args(args)
        .envs(GIT_TEST_ENV)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("unable to run gitter benchmark command");

    assert!(status.success(), "gitter benchmark command failed: {args:?}");
}

fn bench_repository_commands(c: &mut Criterion) {
    c.bench_function("list", |b| {
        b.iter(|| {
            run_gitter(&["list", "-C", ".local", "-d", "3", "-i", "never", "-c", "never"]);
        });
    });

    c.bench_function("git_rev_parse", |b| {
        b.iter(|| {
            run_gitter(&[
                "git",
                "-C",
                ".local",
                "-d",
                "3",
                "-i",
                "never",
                "-c",
                "never",
                "rev-parse",
                "--short",
                "HEAD",
            ]);
        });
    });

    c.bench_function("exec_echo", |b| {
        b.iter(|| {
            run_gitter(&[
                "exec",
                "-C",
                ".local",
                "-d",
                "3",
                "-i",
                "never",
                "-c",
                "never",
                "-q",
                "echo",
                "ok",
            ]);
        });
    });
}

criterion_group!(benches, bench_repository_commands);
criterion_main!(benches);

