# gitter

[![Latest release](https://img.shields.io/github/v/release/eendroroy/gitter-rs)](https://github.com/eendroroy/gitter-rs/releases/latest)
[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-blue)](LICENSE)

Run a command in all your Git repositories, and see which ones have uncommitted or unpushed work.

`gitter` finds the repositories in a directory, so there is nothing to set up:

<img src="assets/demo.svg" width="100%" alt="A terminal in which gitter lists four repositories, shows the two with uncommitted or unpushed work, pulls each one, and compares them with a recorded list">

## Features

- Runs Git commands, programs, Bash snippets and script files, one repository after another or several at once with `-j`
- Picks repositories by name, path, branch, language, age, uncommitted or unpushed work, and more
- Fills in details of the repository, such as its name or branch, in commands and scripts
- Shows what would run with `--dry-run`
- Records your repositories in a file, to check them, clone them again later, or group them with labels
- Saves commands that you use often under a name, for you or for one workspace
- Runs a command again only where it failed, and deletes branches that are merged
- Prints aligned, colored lines that you can change, or JSON for scripts
- Completes commands with the Tab key in five shells, and has man pages

## Installation

The package is called `gitter-rs`, and the command is `gitter`. You also need [Git](https://git-scm.com).

**Homebrew** (macOS and Linux)

```bash
brew tap eendroroy/tools
brew trust eendroroy/tools
brew install eendroroy/tools/gitter-rs
```

**mise**

```bash
mise use -g github:eendroroy/gitter-rs@latest
```

**Download**: get the program for Linux, macOS or Windows, each for Intel/AMD (`x86_64`) and ARM (`aarch64`), from the [latest release](https://github.com/eendroroy/gitter-rs/releases/latest).

**Cargo** builds it from source, which needs Rust 1.96 or newer:

```bash
cargo install --git https://github.com/eendroroy/gitter-rs gitter-rs
```

`cargo install gitter-rs` works too, but the version on [crates.io](https://crates.io/crates/gitter-rs) can be older than the latest release.

To complete commands, options and your saved commands with the Tab key, follow the line for your shell in `gitter help completions`. For man pages, run `gitter man --write ~/.local/share/man/man1`, and then `man gitter`.

## Examples

```bash
gitter ls                            # list your repositories
gitter ls -f 'dirty: || unpushed:'   # only those with uncommitted or unpushed work
gitter --dry-run pull                # show what would run, without running it
gitter -j8 pull                      # run `git pull`, in 8 repositories at once
gitter exec cargo test               # run any program
gitter meta dump                     # record your repositories in a file
gitter run --init                    # create a file for your defaults and saved commands
```

[Getting started](docs/getting-started.md) explains the first steps, and the [recipes](docs/recipes.md) have commands for common tasks.

## Documentation

- [Getting started](docs/getting-started.md) shows the first commands and what they print.
- The [usage guide](docs/README.md) starts from what you want to do, and explains every command, option, filter and placeholder.
- The [configuration file](docs/configuration.md) sets your own defaults, for all commands or for one, and has your [saved commands](docs/configuration.md#saved-commands), for you or for one workspace. See the samples: [global](assets/config/global.toml) and [local](assets/config/local.toml).
- [Troubleshooting](docs/troubleshooting.md) helps if something does not work.
- `gitter help` shows the commands, `gitter help list` explains one of them, and `gitter help filters` explains a topic.
- The [changelog](CHANGELOG.md) lists what changed in each release.

## Contributing

Bug reports, ideas and pull requests are welcome. See the [contributing guide](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).
To report a security problem, follow the [security policy](SECURITY.md).

## License

The project is available as open source under the terms of
the [AGPL3 License](https://www.fsf.org/licensing/licenses/agpl.html).
