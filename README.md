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

To complete commands, options and your saved commands with the Tab key, follow the line for your shell in `gitter help completions`.

## Examples

Look at your repositories:

```bash
gitter ls -f 'dirty: || unpushed:'   # only those with uncommitted or unpushed work
gitter ls --sort time --reverse      # latest commit first
gitter ls --long                     # every detail
gitter ls --tree                     # as a tree of directories
gitter ls --json                     # for scripts
```

Run something in each of them. Without a command of its own, `gitter` runs `git`:

```bash
gitter --dry-run pull                # show what would run, without running it
gitter -j8 fetch                     # in 8 repositories at once
gitter -f 'branch:main' status -s    # options of gitter go before the git command
gitter exec cargo test               # any program
gitter bash 'ls | wc -l'             # a Bash snippet
gitter script ./task.sh              # a script file
```

Keep a list of your repositories in a file, `.gitter.meta.toml`:

```bash
gitter meta dump                     # record the repositories found here
gitter meta                          # compare them with the list
gitter meta sync                     # clone the ones that are missing
gitter meta label backend api web    # group some of them
gitter -f 'label:backend' pull       # and use the group
```

Save your own defaults and commands in a [configuration file](docs/configuration.md):

```bash
gitter run --init                    # create it, with all defaults
gitter run                           # list the commands that you saved in it
gitter run -v                        # with what each of them runs
gitter run update                    # run one of them, here `update`
```

Clean up and try again:

```bash
gitter --failed pull                 # only where the last command failed
gitter tidy                          # show branches that are merged
gitter tidy --delete                 # delete them
```

## Documentation

- [Getting started](docs/getting-started.md) shows the first commands and what they print.
- The [usage guide](USAGE.md) explains every command, option, filter and placeholder.
- The [configuration file](docs/configuration.md) sets your own defaults and saves commands, for you or for one workspace.
- The [recipes](docs/recipes.md) have commands for common tasks, and [troubleshooting](docs/troubleshooting.md) helps if something does not work.
- `gitter help` shows the commands, `gitter help list` explains one of them, and `gitter help filters` explains a topic.
- The [changelog](CHANGELOG.md) lists what changed in each release.

## Contributing

Bug reports, ideas and pull requests are welcome. See the [contributing guide](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).
To report a security problem, follow the [security policy](SECURITY.md).

## License

The project is available as open source under the terms of
the [AGPL3 License](https://www.fsf.org/licensing/licenses/agpl.html).
