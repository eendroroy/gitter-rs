[Usage guide](README.md)

# Commands and options

Everything on one page, to look it up. The links lead to the explanations. `gitter help <COMMAND>` shows the same in the terminal, and only the options that the command accepts.

## Commands

| Command | What it does | Its own options |
| --- | --- | --- |
| [`list`](listing.md), `ls`, `l` | Lists the repositories | `--long` (`-l`), `--tree`, `--json`, `--fetch` |
| [`git <ARGS>`](running.md#git-commands), `g`, or only `<ARGS>` | Runs a Git command in each | [How commands run](#how-commands-run) |
| [`exec <PROGRAM> [ARGS]`](running.md#other-programs), `e` | Runs a program in each | [How commands run](#how-commands-run) |
| [`exec bash -c '<CODE>'`](running.md#shell-code) | Runs shell code in each, also with other shells | [How commands run](#how-commands-run) |
| [`script <PATH> [-- ARGS]`](running.md#a-script-file), `s` | Runs a script file in each | `--shell` (`-S`), `--placeholder` (`-P`), and [how commands run](#how-commands-run) |
| [`run`](configuration.md#saved-commands) | Lists your saved commands | `--verbose` (`-v`) |
| [`run <NAME> [-- ARGS]`](configuration.md#saved-commands) | Runs a saved command | `--verbose` (`-v`), and [how commands run](#how-commands-run) |
| [`run --init`](configuration.md#create-the-files) | Creates a configuration file | `--local`, `--dry-run` |
| [`run --check`](configuration.md#check-your-files) | Looks for mistakes in the configuration files | |
| [`tidy`](running.md#delete-finished-branches) | Shows branches that are merged | `--delete`, `--squashed`, `--fetch` |
| [`completion [SHELL]`](getting-started.md#the-tab-key) | Prints the completions for `bash`, `elvish`, `fish`, `powershell` or `zsh`. Without a name, for the one in `$SHELL`, or else Bash | |
| [`man`](getting-started.md#man-pages) | Prints a man page, or writes all of them | `--write <DIRECTORY>`, `--force`, `--dry-run` |
| `help [COMMAND]` | Explains a command, such as `help meta sync`, or a topic: `filters`, `placeholders`, `config`, `gitterignore` or `completions` | |

These are for [the metafile](metafile.md). All of them take `--file <FILE>`, and those that change something `--dry-run`:

| Command | What it does | Its own options |
| --- | --- | --- |
| [`meta`, `meta status`](metafile.md#compare-status) | Compares the metafile with the repositories on disk | `--fetch`, `--json` |
| [`meta list`](metafile.md#show-list), `ls` | Lists what is recorded | `--json` |
| [`meta init`](metafile.md#start-init) | Creates an empty metafile | `--force` |
| [`meta dump`](metafile.md#record-what-is-here-dump) | Records the repositories on disk | `--prune`, `--replace` |
| [`meta add <URL>`](metafile.md#add-one-or-many-add) | Records an address, or with `-` a list of them | `--path` (`-p`), `--name` (`-N`), `--branch` (`-b`), `--label`, `--clone` |
| [`meta remove <REPO>...`](metafile.md#forget-remove), `rm` | Forgets repositories, but leaves them on disk | |
| [`meta label`, `meta unlabel`](metafile.md#labels) `<LABELS> [REPO]...` | Gives or takes away labels | |
| [`meta sync`](metafile.md#clone-what-is-missing-sync) | Clones what is missing | `--jobs` (`-j`), `--no-checkout`, `--filter-blobs`, `--depth <N>`, `--update-urls` |

`-h` prints a short help, `--help` a longer one, and `-V` or `--version` the version.

## Which repositories

| Option | What it does | Default |
| --- | --- | --- |
| `-C`, `--pwd <DIRECTORY>` | Use this directory as the workspace | The current one |
| `-d`, `--max-depth <N>` | How deep to look: `0` takes only the workspace itself, `1` also repositories directly in it, `2` also those one directory further down, and so on. Repositories inside others are found too | `2` |
| `-f`, `--filter <EXPRESSION>` | Only those that match a [filter](filters.md) | All |
| `--failed` | Only those in which [the last command failed](running.md#run-again-where-it-failed) or was skipped. Not for `meta` | |
| `--worktrees` | Also [linked worktrees](listing.md#linked-worktrees). Not for `meta` and `tidy` | |

## How they are shown

| Option | What it does | Default |
| --- | --- | --- |
| `-s`, `--sort <ORDER>` | [Sort](listing.md#sort) by a detail, such as `time` or `size`, or by a template | `path` |
| `-r`, `--reverse` | Turn the order around | |
| `-t`, `--info-template <TEMPLATE>` | [Change the line](listing.md#change-the-line) about each repository | `{_repo_}  {_dirty_}  {_branch:n_}  {_hash:8_}  {_time:r_}  {_author:n_}` |
| `-a`, `--align <WHEN>` | Align the columns: `always` or `never` | `always` |
| `--color <WHEN>` | Colors in what `gitter` itself prints: `auto`, `always` or `never` | `auto` |

`--color auto` colors standard output and standard error only if they go to a terminal, each on its own. It follows `NO_COLOR` and `CLICOLOR_FORCE`. Commands that `gitter` runs decide on their own colors.

## How commands run

For `git`, `exec`, `script` and `run <NAME>`:

| Option | What it does | Also for |
| --- | --- | --- |
| `-n`, `--dry-run` | Show what would run, without running it | Commands that write a file, and `meta sync`. Before `tidy`, it stops `--delete` |
| `-j`, `--jobs <N>` | Run in [`N` repositories at once](running.md#run-in-several-at-once), instead of 1 | `meta sync`, which clones 4 at once without it, and `--fetch`, which fetches in 8 |
| `--timeout <TIME>` | [Stop a command](running.md#set-a-time-limit) that takes longer, such as `30s` or `5mi` | `--fetch` |
| `--fail-fast` | Skip the rest [after a failure](running.md#if-a-command-fails) | |
| `--ok-status <LIST>` | Exit statuses that [count as success](running.md#a-status-can-be-an-answer) besides 0, such as `1` or `1,3` | |
| `--plain` | [Print only](running.md#choose-what-is-printed) what the commands print | |
| `--group` | Print [each different result once](running.md#compare-the-results), with the repositories that gave it | |
| `--hide-empty` | Leave out repositories [without output](running.md#hide-empty-results) | |
| `--json` | Print the [results as JSON](running.md#get-the-results-as-json) | `list`, `meta status` and `meta list` |
| `-i`, `--show-info <WHEN>` | Show the line about each repository: `always` or `never` | |
| `-c`, `--show-command <WHEN>` | Show the command: `always` or `never` | |
| `-q`, `--quiet` | Hide what the commands print to standard output | |

`--no-defaults` ignores the [defaults](configuration.md#without-defaults) from the configuration files, for example in scripts.

## Where options go

Most options can go before or after the name of the command: `gitter -d 3 ls` and `gitter ls -d 3` are the same. A value can follow its short option directly: `-d3`.

But what follows a Git command or a program belongs to it. So write options of `gitter` before the Git command, or right after `git`, `exec` or `script`:

```sh
gitter --dry-run pull
gitter exec --dry-run cargo test
gitter -j4 fetch     # gitter: four repositories at once
gitter fetch -j4     # Git gets -j4
```

- `--fetch` goes after `list`, `tidy` or `meta status`. `-j` and `--timeout` for it go before: `gitter -j4 ls --fetch`.
- With `meta`, `--dry-run` can go anywhere. `--jobs` goes before `meta` or after `sync`.
- If a value is also the name of a command, write it with `=`: `gitter --pwd=script list` for a directory called `script`.

**An option that a command does not use is an error**, such as `--filter` for `meta remove`. Only `--pwd`, `--color` and `--no-defaults` are accepted everywhere.
