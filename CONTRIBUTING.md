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

The program is then at `target/debug/gitter`. These explain the code:

- [Architecture](docs/architecture.md): how it is organized, and where new code belongs
- [Code guide](docs/code-guide.md): the rules for new code
- [Extend gitter](docs/extending.md): the steps to add a command, an option, a placeholder or a filter

## Making a change

1. Fork the repository and create a branch from `development`.
2. Make the change as the [code guide](docs/code-guide.md) describes, with a test for it in `tests/integration/`.
3. If it changes what users see, update its page in the [usage guide](docs/README.md), and add a line to the "Unreleased" part of the [changelog](CHANGELOG.md). Start the line with `**Breaking:**` if users may have to change how they use `gitter`.
4. Run the checks below.
5. Open a pull request against `development`.

## Checks

```bash
cargo xtask check
```

This runs `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test`, and stops at the first problem. A Clippy warning counts as one.

The tests create Git repositories in `.local`, and replace the ones from the last run. So do not keep anything there, and do not run `cargo test` twice at the same time in one folder. Tests for shells that are not installed, such as `fish`, are skipped.

No checks run on pull requests yet, so please say in yours what you ran, and on which system.

## Other tasks

`cargo xtask` lists all tasks. They are written in Rust, in the `xtask` directory. These are used most:

| Task | What it does |
| --- | --- |
| `cargo xtask fmt` | Formats the code |
| `cargo xtask test filter` | Runs only the tests with `filter` in their name |
| `cargo xtask cov` | Shows the test coverage of each file. `--html` writes a report to `target/llvm-cov/html`, and `--open` also opens it. Needs [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) |
| `cargo xtask bench` | Measures the speed of `list`, `git` and `exec` in 50 small repositories that it creates |
| `cargo xtask install` | Installs your working copy as `gitter` |
| `cargo xtask mac`, `linux`, `win` or `all` | Builds for these systems, and puts a zip for each target and their checksums in `artifacts/release` |

Some have a short name in [`.cargo/config.toml`](.cargo/config.toml), such as `cargo cov`. An alias must not have the name of a Cargo command, as Cargo then ignores it.

**Benchmarks** depend on the computer, so compare only numbers from the same one, with nothing else running. For a quick look:

```bash
cargo xtask bench -- --sample-size 10 --warm-up-time 0.2 --measurement-time 0.5
```

**The builds** for Linux and Windows need [cross](https://github.com/cross-rs/cross) and Docker, and those for Mac need a Mac.

**`gitter run`** in this directory lists commands for working on `gitter`, from [`.gitter/config.toml`](.gitter/config.toml). `gitter run fixtures` shows the repositories of the tests, to try things on. `gitter run publish` pushes, and is only for the maintainer.

**The man pages** come from the same text as `--help`: the comments of the options in `src/cli/args`. To see them after a change, write them to `artifacts`, which Git ignores:

```bash
cargo run -- man --write artifacts/man/man1 --force
MANPATH=artifacts/man man gitter-list
```

## Commit messages

Start with the kind of change, then say what it does:

```text
feat(meta): add the --prune option
fix: stop quietly when the output pipe is closed
docs: explain filters with spaces
```

## Releases

This is for the maintainer. When the [changelog](CHANGELOG.md) is ready, this checks the version and shows the next steps. It does not tag, push or publish anything:

```bash
cargo release-check 0.5.0
```

The [release workflow](.github/workflows/release.yml) makes the downloads, for some systems with other targets than `cargo xtask`, such as `x86_64-unknown-linux-gnu` instead of `x86_64-unknown-linux-musl`. It uses the aliases `release-notes` and `release-build`, so check it if you change one of them.

`cargo release-notes 0.5.0` prints the text for the release page, from the changelog. If the changelog has no part for the version, nothing is released. A pre-release such as `0.5.0.rc.1` gets the "Unreleased" part.

The actions in the workflow are fixed to a commit, such as `actions/checkout@11d5960... # v4.4.0`. A tag can be moved to other code, a commit cannot, and the workflow builds what people download. They are updated by hand. This shows the versions of an action with their commits:

```bash
git ls-remote --tags --sort=-version:refname https://github.com/actions/checkout
```

If a version is there twice, take the commit of the line that ends in `^{}`. Read what has changed, and then replace the commit and the version in the comment. `dtolnay/rust-toolchain` has no versions for this: take the newest commit of its `master` branch, as those of `stable` can be deleted.

## License

Your contribution is published under the [license of the project](LICENSE), AGPL-3.0.
