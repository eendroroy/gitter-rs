# gitter-rs

A fast, concurrent CLI utility for running commands across multiple Git repositories.

`gitter-rs` scans a directory tree, discovers Git repositories, collects repository metadata,
and executes commands in each repository context.
It is designed for monorepo-adjacent workflows, workspace maintenance, and bulk Git operations.

## Features

- Finds the Git repositories in a directory tree, and reads their details concurrently
- Runs Git commands, programs, Bash snippets and script files in each of them, one after another or several at once
- Filters repositories by name, path, branch, language, age, uncommitted or unpushed work, and more
- Placeholders for repository details in commands, scripts and templates
- Previews commands with `--dry-run`
- Records the repositories of a workspace in a file, to clone and check them later
- Colored and aligned output with a configurable template, or JSON for scripts
- Shell completions

## Installation

### Using `cargo`

```bash
cargo install gitter-rs
```

### Using homebrew (Mac and Linux)

```bash
brew tap eendroroy/tools               # tap
brew trust eendroroy/tools             # trust
brew install eendroroy/tools/gitter-rs # install
```

### Using mise

```bash
mise ls-remote github:eendroroy/gitter-rs      # check releases
mise install github:eendroroy/gitter-rs@latest # install
mise use -g github:eendroroy/gitter-rs@latest  # global use
```

### From source

```bash
git clone https://github.com/eendroroy/gitter-rs.git
cd gitter-rs
cargo install --path .
```

Or build manually:

```bash
cargo build --release
```

Binary:

```bash
target/release/gitter
```

### Releases

Prebuilt binaries available at [GitHub releases](https://github.com/eendroroy/gitter-rs/releases/)

## Manual

See the [usage guide](USAGE.md) for commands, options, filters, placeholders, and examples.
See the [changelog](CHANGELOG.md) for what changed in each release.

Use the help menu

```bash
gitter help          # help menu
gitter help list     # one command
gitter help filters  # topics: placeholders, gitterignore, filters, completions
```

## Examples

`git` is the default command, so `gitter <args>` is the same as `gitter git <args>`.

```bash
gitter list                              # list repositories (aliases: ls, l)
gitter ls -d 3 -f 'branch:master'        # deeper search, filtered
gitter ls -f 'dirty: || ahead:'          # uncommitted or unpushed work
gitter ls --sort time --reverse          # latest commit first
gitter ls --long                         # every detail, on several lines
gitter ls --json                         # the same for scripts

gitter pull                              # $(git pull) in every repo
gitter -j8 fetch                         # in 8 repositories at once
gitter --dry-run pull                    # show what would run, without running it
gitter git checkout develop              # same as above, explicit
gitter -f '! name:gitter-rs' status -s   # gitter options go before git args
gitter -- -c color.ui=never log -1       # `--` for git flags clashing with gitter's

gitter exec cargo test                   # run any program
gitter exec echo '{_name_}'              # placeholders
gitter exec -q make                      # hide stdout
gitter --plain exec cat VERSION          # only what the commands print
gitter exec --fail-fast cargo test       # stop after the first failure
gitter bash 'ls | wc -l'                 # bash -c

gitter script ./task.sh                  # run a script (uses $SHELL)
gitter script ./task.sh --shell zsh -P   # pick shell, process placeholders
gitter script ./task.sh -- '{_name_}' -v # arguments for the script

gitter meta init                         # create .gitter.meta.toml
gitter meta add https://host/repo.git -b main --clone
gitter meta remove repo                  # alias: rm (never deletes from disk)
gitter meta dump                         # record repos found in the workspace
gitter meta dump --prune                 # also forget the ones that are gone
gitter meta sync -j 8 --dry-run          # preview parallel clones
gitter meta                              # status: ok / dirty / missing / wrong-remote / wrong-branch / untracked
gitter meta list                         # alias: ls (--json for scripts)
gitter completion zsh > ~/.zfunc/_gitter # shell completion
gitter help placeholders                 # topics: placeholders, gitterignore, filters, completions
```

## Contributing

Bug reports, ideas and pull requests are welcome. See the [contributing guide](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).
To report a security problem, follow the [security policy](SECURITY.md).

## License

The project is available as open source under the terms of
the [AGPL3 License](https://www.fsf.org/licensing/licenses/agpl.html).
