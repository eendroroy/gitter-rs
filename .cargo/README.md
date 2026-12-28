# Cargo aliases

[`config.toml`](config.toml) gives the tasks of this project short names. They work in every folder of the repository, and there is nothing to set up.

You can add more arguments at the end: `cargo cov --lcov` runs `cargo llvm-cov --lcov`.

## Every day

| Alias | Runs | What it does |
| --- | --- | --- |
| `cargo xtask` | The program in [`xtask`](../xtask) | Lists all tasks. `cargo xtask <TASK>` runs one |
| `cargo check-all` | `cargo xtask check` | Checks formatting, Clippy and tests, as before a pull request |

## Test coverage

These need [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov): `cargo install cargo-llvm-cov`.

| Alias | Runs | What it does |
| --- | --- | --- |
| `cargo cov` | `cargo llvm-cov` | Runs the tests, and shows the coverage of each file |
| `cargo cov-summary` | `cargo llvm-cov --summary-only` | Shows only the totals of each file |
| `cargo cov-html` | `cargo llvm-cov --html` | Writes a report to `target/llvm-cov/html` |
| `cargo cov-show` | `cargo llvm-cov --open` | Writes that report, and opens it in your browser |

## Builds for other systems

They put a zip for each target and their checksums in `artifacts/release`. The [contributing guide](../CONTRIBUTING.md#other-tasks) says what they need.

| Alias | Runs | What it builds |
| --- | --- | --- |
| `cargo dist-mac` | `cargo xtask mac` | Both Mac builds |
| `cargo dist-linux` | `cargo xtask linux` | Both Linux builds |
| `cargo dist-win` | `cargo xtask win` | Both Windows builds |
| `cargo dist-all` | `cargo xtask all` | All of them. Without a Mac, those for Linux and Windows |

## Releases

| Alias | Runs | What it does |
| --- | --- | --- |
| `cargo release-check 0.5.0` | `cargo xtask release-check 0.5.0` | Checks that this version is ready to be released. It does not tag, push or publish anything |
| `cargo release-notes 0.5.0` | `cargo xtask release-notes 0.5.0` | Prints the text for the release page |
| `cargo release-build` | `cargo build --release --verbose` | Builds `gitter` as for a release, for your system or another one: `--target <TARGET>` |

The [release workflow](../.github/workflows/release.yml) uses `release-notes` and `release-build`. If you rename or change one of them, check the workflow too.

## Adding an alias

- Do not use the name of a Cargo command, such as `check` or `install`. Cargo then ignores the alias.
- An alias is only a short form of one command. If a task needs more than that, add it to [`xtask`](../xtask), and point the alias to it.
- Add the alias to this page.
