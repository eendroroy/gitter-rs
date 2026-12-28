# Contributing to gitter

Thank you for helping. Bug reports, ideas, documentation fixes and code are all welcome.

By taking part, you agree to follow the [code of conduct](CODE_OF_CONDUCT.md).

## Reporting a bug or suggesting a feature

Look through the [open issues](https://github.com/eendroroy/gitter-rs/issues) first, then
[open a new one](https://github.com/eendroroy/gitter-rs/issues/new/choose).
Do not report security problems there: see the [security policy](SECURITY.md).

Before you work on a large change, open an issue, so that we can agree on it first.

## Setting up

You need [Rust](https://rustup.rs) 1.96 or newer, Git and Bash.

```bash
git clone https://github.com/eendroroy/gitter-rs.git
cd gitter-rs
git checkout development
cargo build
```

The program is then at `target/debug/gitter`. To find your way in the code, read about its [architecture](docs/architecture.md).

## Making a change

1. Fork the repository and create a branch from `development`.
2. Make the change, with a test for it in `tests/integration/`.
3. If it changes what users see, update its page in the [usage guide](USAGE.md), and add a line to the "Unreleased" part of the [changelog](CHANGELOG.md). Start the line with `**Breaking:**` if users may have to change how they use `gitter`.
4. Run the checks below.
5. Open a pull request against `development`.

## Checks

```bash
cargo fmt --check
cargo clippy --all-targets
cargo test
```

Your change should not add new Clippy warnings.

The tests create Git repositories in `.local`, and replace the ones from the last run. So do not keep anything there, and do not run `cargo test` twice at the same time in one folder. Tests for shells that are not installed, such as `fish`, are skipped.

No checks run on pull requests yet, so please say in yours what you ran, and on which system.

To measure speed, see the [benchmarks](benches/README.md).

## Commit messages

Start with the kind of change, then say what it does:

```text
feat(meta): add the --prune option
fix: stop quietly when the output pipe is closed
docs: explain filters with spaces
```

## License

Your contribution is published under the [license of the project](LICENSE), AGPL-3.0.
