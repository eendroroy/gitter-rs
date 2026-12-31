[Usage guide](README.md)

# Configuration file

You do not need a configuration file. It helps if you type the same things again and again:

- **[Defaults](#defaults)** are options that always apply, such as how deep to look for repositories.
- **[Saved commands](#saved-commands)** are long commands with a short name.

## Create the files

```sh
gitter run --init           # create your own file
gitter run --init --local   # create one for this workspace
```

The first command shows where the file is. Open it in an editor, and change it, for example to this:

```toml
[defaults]
max-depth = 4

[defaults.list]
tree = true

[commands.update]
about = "Pull everything that is clean and behind"
filter = "behind: && !dirty:"
run = ["git", "pull", "--ff-only"]
```

Now `gitter` always looks four levels deep, `gitter ls` shows a tree, and there is a new command, `gitter run update`.

The format is [TOML](https://toml.io): text needs quotes, numbers and `true` or `false` do not. `--init` never overwrites a file, and with `--dry-run`, it only shows what it would write.

## The two files

| File | Applies to | Where it is |
| --- | --- | --- |
| Global ([sample](../assets/config/global.toml)) | Everything you do | `~/.config/gitter/config.toml`, or `%APPDATA%\gitter\config.toml` on Windows. If `XDG_CONFIG_HOME` is set to an absolute path, `$XDG_CONFIG_HOME/gitter/config.toml` on every system |
| Local ([sample](../assets/config/local.toml)) | One workspace | `.gitter/config.toml` in the directory in which you run `gitter`. Not in those above it, and not in the one of `--pwd` |

Both are optional, and have the same format. `gitter help config` shows where they are, and what they can have.

A new file names every possible setting. Those that it sets have the usual values, and comments name the others, which would change something. Delete the lines that you do not want to decide: they stay as they are even if a later version of `gitter` has other defaults, and those in the local file come before your global ones.

**The local file wins. What it does not set comes from the global file.** That is true for each setting on its own, also inside a saved command. With the global file from above, this local file looks less deep, and lets `update` pull only repositories with the [label](metafile.md#labels) `app`. The rest of `update` stays the same:

```toml
[defaults]
max-depth = 1

[commands.update]
filter = "label:app && behind: && !dirty:"
```

### Ignore the global file

A workspace can ignore the global file, or a section of it. This only works in the local file:

```toml
[local.config]
ignore-global = true   # or a list, such as ["display", "defaults", "commands"]
```

With ignored commands, a local command also takes nothing from the global one with the same name.

## Without Unicode

`gitter` draws trees and the [progress bar](running.md#progress) with Unicode characters. If your terminal or font shows them as boxes or question marks, turn them off, in either file:

```toml
[display]
unicode = false
```

```text
.
|- scratch
`- libs
   `- api
```

- `true` is the usual value. In the local file, it brings them back if the global file turns them off.
- `gitter` then draws only with ASCII. Names, commit messages and what commands print stay as they are.
- It is about your terminal, not about an option, so `--no-defaults` does not change it.

## Defaults

Four options can have a default for all commands. Write them below `[defaults]`:

| Setting | Example | What it does |
| --- | --- | --- |
| `max-depth` | `4` | How many levels of directories to look in |
| `sort` | `"name"` | [The order](listing.md#sort) of the repositories |
| `info-template` | `"{_repo_}  {_branch:n_}"` | [The line](listing.md#change-the-line) about each repository |
| `align` | `"never"` | Whether to align the columns |

### Defaults for one command

A command of `gitter` can have defaults of its own, below `[defaults.<COMMAND>]`. Use the long names of the [options](commands.md), without `--`:

```toml
[defaults.list]
tree = true

[defaults.git]
jobs = 8
timeout = "1mi"

[defaults.meta.sync]
jobs = 8
```

Now `gitter ls` shows a tree, and `gitter fetch` runs in eight repositories at once.

| Section | Possible settings |
| --- | --- |
| `[defaults.list]` | `long`, `tree`, `json`, `fetch`, `jobs`, `timeout`, `worktrees`, `max-depth`, `sort`, `reverse`, `info-template`, `align` |
| `[defaults.git]`, `[defaults.exec]`, `[defaults.script]` | `jobs`, `fail-fast`, `timeout`, `plain`, `quiet`, `show-info`, `show-command`, `max-depth`, `sort`, `reverse`, `info-template`, `align` |
| `[defaults.tidy]` | `fetch`, `jobs`, `timeout`, `max-depth`, `sort`, `reverse`, `align` |
| `[defaults.meta]` | `file`, the name of the [metafile](metafile.md#the-file) for all commands of `meta` |
| `[defaults.meta.status]` | `json`, `fetch`, `jobs`, `timeout`, `max-depth`, `sort`, `reverse`, `align` |
| `[defaults.meta.list]` | `json`, `align` |
| `[defaults.meta.sync]` | `jobs`, `no-checkout`, `align` |
| `[defaults.meta.dump]` | `max-depth`, `sort`, `reverse`, `align` |

- **Only `gitter` gets these options**, never what runs in the repositories: with `quiet = true` below `[defaults.git]`, `gitter pull` still runs `git pull`, not `git pull --quiet`. To run a command with options of its own, [save it](#saved-commands).
- Use the full name of the command: `list`, not `ls`. `[defaults.git]` also counts for `gitter pull`, and `[defaults.meta.status]` for `gitter meta`.
- An option that you type wins over a default that does not go together with it: with `tree = true`, `gitter ls --json` still prints JSON.
- For `list`, `tidy` and `meta status`, `jobs` and `timeout` only matter when they fetch.
- `fetch = true` and `file` only work in the global file. See [files from other people](#files-from-other-people).
- With `jobs` above 1 or a `timeout`, commands get no input. A Git command that asks something then needs `--no-defaults`.

### Without defaults

`--no-defaults` ignores all defaults, from both files. Use it to turn off a flag for once, and in scripts, so that they do the same for everyone:

```sh
gitter --no-defaults ls
```

### What cannot be a default

Options that choose repositories, such as `filter`, `failed` and `pwd`, can only be set in a saved command. As a default, you could forget them, and then a command would run in other places than you think. `dry-run`, and options that delete or overwrite something, such as `tidy --delete`, cannot be a default either. The same goes for `ok-status`, which would hide failures, and `group`, with which commands get no input. Saved commands can have both.

## Saved commands

Give a command that you use often a short name. Write it in one of the two files:

```toml
[commands.update]
about = "Pull everything that is clean and behind"
filter = "behind: && !dirty:"
jobs = 8
run = ["git", "pull", "--ff-only"]
```

Now `gitter run update` is short for `gitter -f 'behind: && !dirty:' -j8 git pull --ff-only`.

### Run them

```sh
gitter run                        # list them
gitter run -v                     # list them, with the full commands
gitter run update                 # run one
gitter run update -n              # only show what it would do
gitter run update -f 'name:api'   # both filters must match
gitter run update -j1             # wins over the saved `jobs`
gitter run update -- --rebase     # goes to the end of the command
```

With a name, `-v` shows the full command on standard error, and then runs it. You can copy it. [Defaults](#defaults) are not in it, as they apply to other commands too:

```text
update  Pull everything that is clean and behind
        $ gitter --filter='behind: && !dirty:' --jobs=8 git pull --ff-only
```

### Write one

A saved command starts with `[commands.<NAME>]`. It has `run`, and can have `about`, a description for the list, and [options](#options).

`run` is what you would type after `gitter`, with each word as a text of its own:

| You would type | Write |
| --- | --- |
| `gitter pull --ff-only` | `run = ["git", "pull", "--ff-only"]` |
| `gitter exec cargo test` | `run = ["exec", "cargo", "test"]` |
| `gitter exec bash -c 'ls \| wc -l'` | `run = ["exec", "bash", "-c", "ls \| wc -l"]` |
| `gitter list --tree` | `run = ["list", "--tree"]` |

The first word is always a command of `gitter`, so write `"git"` before a Git command. `run`, `completion`, `man` and `help` cannot be saved. No shell takes the list apart, and [placeholders](placeholders.md) work as usual.

### Options

Use the long name of an [option that many commands share](commands.md#which-repositories), without `--`:

| Setting | Example | What it does |
| --- | --- | --- |
| `filter` | `"label:app && !dirty:"` | [Choose](filters.md) the repositories |
| `pwd` | `"/home/ada/projects"` | Look in this directory. `~` does not work here |
| `max-depth` | `4` | How many levels of directories to look in |
| `sort` | `"time"` | The order of the repositories |
| `jobs` | `8` | Run in several repositories at once |
| `timeout` | `"30s"` | Stop a command that takes longer |
| `ok-status` | `1` or `"1,3"` | Exit statuses that [count as success](running.md#a-status-can-be-an-answer) |
| `info-template` | `"{_repo_}  {_branch:n_}"` | The line about each repository |
| `align`, `show-info`, `show-command` | `"always"` or `"never"` | What the output looks like |
| `plain`, `quiet`, `json`, `group`, `hide-empty` | `true` or `false` | How much of the output to print |
| `reverse`, `fail-fast`, `dry-run`, `failed`, `worktrees`, `no-defaults` | `true` or `false` | As on the command line |

The command must accept the option: `list` has no `quiet`, for example. An option that belongs to one command goes into `run`: `run = ["list", "--fetch"]`.

## Which value counts

If an option is set in several places, `gitter` takes the first of these:

1. the command line: `gitter --sort time ls`
2. the saved command
3. the defaults for the command, such as `[defaults.list]`: first in the local file, then in the global one
4. the defaults for all commands, in `[defaults]`: first in the local file, then in the global one
5. the usual default of `gitter`

There is one exception: a `filter` on the command line does not replace the one of a saved command. Only repositories that match both are used.

## Check your files

After a change, look for mistakes in both files:

```sh
gitter run --check
```

```text
.gitter/config.toml: ok
/home/ada/.config/gitter/config.toml: 2 mistakes
  in [defaults.list], `long` needs true or false
  in [commands.update], unknown option `filtr`, did you mean `filter`?
```

It lists all mistakes, and exits with status 1 if there are any. It also looks into the saved commands, without running them. What a command does with its own arguments is not checked, such as whether `git pul` exists.

Without the check, you notice a mistake like this:

- If a saved command has a wrong option, or no `run`, only this command does not run.
- With any other mistake, no command runs, except `gitter run --check`, `help`, `completion`, `man`, `--help` and `--version`. The message names the file and the problem.

## Files from other people

A local file can come with a directory that you got from someone else, and a saved command can run any program. So look at it before you use `gitter run` there:

- Nothing in the file runs by itself, only with `gitter run <NAME>`. `gitter run -v` lists all commands with what they run, and marks those from the local file.
- If the local file changes one of your global commands, `gitter` says so when you run it: ``Using `update` with the changes in .gitter/config.toml.``
- `gitter` does not read such files in the repositories that it finds. It shows control characters in them as text, such as `\u{1b}`, so that they cannot clear the screen or hide something.

Its defaults count at once, for example how deep to look. `--no-defaults` ignores them. They cannot delete anything, and two settings are errors in a local file:

- `fetch = true`, as `git fetch` can run programs that the configuration of a repository names, such as `core.sshCommand`. `fetch = false` is fine
- `file` below `[defaults.meta]`, as it could name any of your files, for `gitter meta dump --replace` to overwrite

If you set `fetch = true` in your global file, `gitter ls` also fetches in a directory from someone else. Use `--no-defaults` there.
