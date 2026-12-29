[Usage guide](../USAGE.md)

# Configuration file

You do not need a configuration file. It helps if you type the same options or commands again and again:

- **Defaults** are options that always apply, such as how deep to look for repositories. They can be for all commands, or for a single one.
- **Saved commands** are long commands with a short name.

## Start with an example

Create the file, and open it in an editor. The first command shows where it is, usually `~/.config/gitter/config.toml`, or `%APPDATA%\gitter\config.toml` on Windows:

```sh
gitter run --init
```

It has all [defaults](#defaults) with their usual values, so nothing changes yet, and an example of a saved command. You can also [look at it here](../assets/config/global.toml). Change it to this:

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

Now `gitter` always looks four levels deep, `gitter ls` shows a tree, and there is a new command:

```sh
gitter run                    # list the saved commands
gitter run -v                 # list them, with the full commands
gitter run update --dry-run   # show what it would do
gitter run update             # do it
```

The last one is short for:

```sh
gitter -f 'behind: && !dirty:' git pull --ff-only
```

The format of the file is [TOML](https://toml.io): text needs quotes, numbers and `true` or `false` do not.

## The two files

| File | Applies to | Where it is |
| --- | --- | --- |
| Global | everything you do | `~/.config/gitter/config.toml` |
| Local | one workspace | `.gitter/config.toml` in the directory in which you run `gitter` |

Both have the same format, and both are optional.

### Create them

```sh
gitter run --init           # create the global file, with all defaults
gitter run --init --local   # create the local file, with examples
gitter run --check          # look for mistakes in both
gitter help config          # show where they are, and what they can have
```

- **The global file** ([sample](../assets/config/global.toml)) has all defaults with their usual values. They stay as they are, also if a later version of `gitter` has others, so delete the lines that you do not want to decide yourself.
- **The local file** ([sample](../assets/config/local.toml)) has examples: the usual defaults, and three saved commands. Its defaults come before your global ones, so delete the lines that the global file should decide.

`--init` never overwrites a file. With `--dry-run`, it only shows what it would write.

### How they work together

**The local file wins. What it does not set comes from the global file.** That is true for each setting on its own, in `[defaults]` and inside a saved command. With the global file from above, this local file looks less deep, and lets `update` pull only repositories with the [label](metafile.md#labels) `app`:

```toml
[defaults]
max-depth = 1

[commands.update]
filter = "label:app && behind: && !dirty:"
```

| Setting | Value in this workspace | From |
| --- | --- | --- |
| `max-depth` | `1` | local |
| `filter` of `update` | `"label:app && behind: && !dirty:"` | local |
| `about` and `run` of `update` | as above | global |

To turn off a global `plain = true`, write `plain = false`.

The local file is only read from the current directory: not from the directories above it, and not from the one that you give with `--pwd`.

### Ignore the global file

If a workspace should not use the global file, say so in the local file, below `[local.config]`:

```toml
[local.config]
ignore-global = true
```

Or name the sections to ignore:

| Setting | Global defaults | Global commands |
| --- | --- | --- |
| `ignore-global = true` | ignored | ignored |
| `ignore-global = ["defaults"]` | ignored | used |
| `ignore-global = ["commands"]` | used | ignored |
| `ignore-global = false`, or nothing | used | used |

With ignored commands, a local command also takes nothing from the global one with the same name.

`[local.config]` is only for the local file. In the global file, `gitter` does not read this section, so nothing in it has an effect.

## Defaults

Four options can have a default for all commands. Write them below `[defaults]`:

| Setting | Example | What it does |
| --- | --- | --- |
| `max-depth` | `4` | How many levels of directories to look in |
| `sort` | `"name"` | [The order](options.md#sorting-and-templates) of the repositories |
| `info-template` | `"{_repo_}  {_branch:n_}"` | The line about each repository, with [placeholders](placeholders.md) |
| `align` | `"never"` | Whether to align the columns |

### Defaults for one command

A command of `gitter` can have defaults of its own, below `[defaults.<COMMAND>]`. Use the long names of the options, without `--`:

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
| `[defaults.git]`, `[defaults.exec]`, `[defaults.bash]`, `[defaults.script]` | `jobs`, `fail-fast`, `timeout`, `plain`, `quiet`, `show-info`, `show-command`, `max-depth`, `sort`, `reverse`, `info-template`, `align` |
| `[defaults.tidy]` | `fetch`, `jobs`, `timeout`, `max-depth`, `sort`, `reverse`, `align` |
| `[defaults.meta]` | `file`, for all commands of `meta`, [only in the global file](#files-from-other-people). It is relative to the current directory, or to the one of `--pwd`. The filter `label:` of other commands still reads `.gitter.meta.toml` |
| `[defaults.meta.status]` | `json`, `fetch`, `jobs`, `timeout`, `max-depth`, `sort`, `reverse`, `align` |
| `[defaults.meta.list]` | `json`, `align` |
| `[defaults.meta.sync]` | `jobs`, `no-checkout`, `align` |
| `[defaults.meta.dump]` | `max-depth`, `sort`, `reverse`, `align` |

These are options of `gitter` itself, and only `gitter` gets them. They never become arguments of what runs in the repositories: with `quiet = true` below `[defaults.git]`, `gitter pull` still runs `git pull`, not `git pull --quiet`. An option of Git or of another program, such as `rebase = true`, is an error. To run a command with such options, [save it](#saved-commands).

Good to know:

- Use the full name of the command: `list`, not `ls`. The defaults also count if you type the short one.
- `[defaults.git]` also counts without the word `git`, as in `gitter pull`. `[defaults.meta.status]` also counts for `gitter meta`.
- An option that you type wins over a default that does not go together with it: with `tree = true`, `gitter ls --json` still prints JSON.
- For `list`, `tidy` and `meta status`, `jobs` and `timeout` only matter when they fetch.
- `fetch = true` only works in the global file. The local one can only turn it off, with `fetch = false`. See [files from other people](#files-from-other-people).
- With `jobs` above 1 or a `timeout`, commands get no input. A Git command that asks something then needs `--no-defaults`.

### Without defaults

`--no-defaults` ignores all defaults, from both files. Use it to turn off a flag for once, and in scripts, so that they do the same for everyone:

```sh
gitter --no-defaults ls
```

### What cannot be a default

Options that choose repositories, such as `filter`, `failed` and `pwd`, can only be set in a saved command. As a default, you could forget them, and then a command would run in other places than you think. `dry-run`, and options that delete or overwrite something, such as `tidy --delete` and `meta dump --prune`, cannot be a default either.

## Saved commands

A saved command starts with `[commands.<NAME>]`, and you run it with `gitter run <NAME>`. It can have:

| Setting | What it is |
| --- | --- |
| `run` | What to run. Required |
| `about` | A description, for the list of `gitter run` |
| [options](#options-of-a-saved-command) | How to run it, such as `filter` or `jobs` |

### What to run

`run` is what you would type after `gitter`. Each word is a text of its own:

| You would type | Write |
| --- | --- |
| `gitter git pull --ff-only` | `run = ["git", "pull", "--ff-only"]` |
| `gitter exec cargo test` | `run = ["exec", "cargo", "test"]` |
| `gitter bash 'ls \| wc -l'` | `run = ["bash", "ls \| wc -l"]` |
| `gitter list --tree` | `run = ["list", "--tree"]` |

The first word is always a command of `gitter`. So write `"git"` before a Git command and `"exec"` before a program. `run`, `completion`, `man` and `help` cannot be saved.

### Options of a saved command

Use the long name of a [common option](options.md), without `--`:

| Setting | Example | What it does |
| --- | --- | --- |
| `filter` | `"label:app && !dirty:"` | [Choose](filters.md) the repositories |
| `pwd` | `"/home/ada/projects"` | Look in this directory. `~` does not work here |
| `max-depth` | `4` | How many levels of directories to look in |
| `sort` | `"time"` | The order of the repositories |
| `jobs` | `8` | Run in several repositories at once |
| `timeout` | `"30s"` | Stop a command that takes longer |
| `info-template` | `"{_repo_}  {_branch:n_}"` | The line about each repository |
| `align`, `show-info`, `show-command` | `"always"` or `"never"` | What the output looks like |
| `plain`, `quiet`, `json` | `true` or `false` | How much of the output to print |
| `reverse`, `fail-fast`, `dry-run`, `failed`, `worktrees`, `no-defaults` | `true` or `false` | As on the command line |

Two things to know:

- The command must accept the option. `list` has no `quiet`, for example.
- An option that belongs to one command goes into `run`, not here: `run = ["list", "--fetch"]`.

[Save commands](commands.md#save-commands) shows how to add options and arguments when you run one.

## Which value counts

If an option is set in several places, `gitter` takes the first of these:

1. the command line: `gitter --sort time ls`
2. the saved command
3. the defaults for the command, such as `[defaults.list]`: first in the local file, then in the global one
4. the defaults for all commands, in `[defaults]`: first in the local file, then in the global one
5. the usual default of `gitter`

The global file does not count if the local one [ignores it](#ignore-the-global-file).

There is one exception: a `filter` on the command line does not replace the one of a saved command. Only repositories that match both are used.

## If there is a mistake

| Mistake | What happens |
| --- | --- |
| The file is not valid TOML, `[defaults]`, `[defaults.<COMMAND>]` or `[local.config]` has a wrong setting, or `run` is not a list | No command runs, except `help`, `completion` and `man` |
| A saved command has a wrong option, or no `run` | Only this command does not run |

The message names the file and the problem.

### Check your files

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

It lists all mistakes, not only the first one, and exits with status 1 if there are any. It also looks into the saved commands, without running them: their options, filters and [placeholders](placeholders.md) in `info-template` and `sort`. What a command does with its own arguments is not checked, such as whether `git pul` exists.

## Files from other people

A saved command can run any program. A local file can come with a directory that you got from someone else, so look at it before you use `gitter run` there:

- `gitter run -v` lists all commands with what they run, and marks those that are in the local file.
- When you run one of your global commands and the local file changes it, `gitter` says so: ``Using `update` with the changes in .gitter/config.toml.``

Nothing in the file runs by itself, only with `gitter run <NAME>`. `gitter` does not read such files in the repositories that it finds, and shows control characters in them as text, such as `\u{1b}`, so that they cannot clear the screen or hide something.

Its defaults do count at once, so look at them too: `max-depth` changes how many repositories are found, for example. `--no-defaults` ignores them. They cannot delete anything, and two settings are errors in a local file:

- `fetch = true`, as `git fetch` can run programs that the configuration of a repository names, such as `core.sshCommand`
- `file` below `[defaults.meta]`, as it could name any of your files, for `gitter meta dump --replace` to overwrite

If you set `fetch = true` in your global file, `gitter ls` also fetches in a directory from someone else. Use `--no-defaults` there.

## Another place for the global file

If the variable `XDG_CONFIG_HOME` is set to an absolute path, the global file is `$XDG_CONFIG_HOME/gitter/config.toml`, on every system.
