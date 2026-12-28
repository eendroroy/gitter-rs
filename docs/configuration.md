[Usage guide](../USAGE.md)

# Configuration file

`gitter` works without a configuration file. With one, you can change the [defaults](#defaults) of some options, and [save commands](#saved-commands) under a name.

## Where it is

There can be two files. `gitter` reads both:

1. `.gitter/config.toml` in the current directory, for one workspace
2. your own file, for all of them

| System | Your own file |
| --- | --- |
| Linux and macOS | `~/.config/gitter/config.toml` |
| Windows | `%APPDATA%\gitter\config.toml` |
| Any, if `XDG_CONFIG_HOME` is set | `$XDG_CONFIG_HOME/gitter/config.toml` |

`XDG_CONFIG_HOME` must be an absolute path; otherwise it is ignored. To see the paths on your computer, and a summary of this page:

```sh
gitter help config
```

`gitter` does not create the files. On Linux and macOS, you can create your own with:

```sh
mkdir -p ~/.config/gitter
touch ~/.config/gitter/config.toml
```

### If you have both

The file in the current directory comes first. Everything that it does not set comes from your own file, if it is there:

- In `[defaults]`: if it only sets `sort`, the `max-depth` of your own file still applies.
- Saved commands: those of both files are there.
- A command with the same name in both: each setting counts on its own.

For example, your own file has the command `update` from [below](#example). To pull only some repositories in one workspace, its `.gitter/config.toml` needs only the filter:

```toml
[commands.update]
filter = "label:app && behind: && !dirty:"
```

`about`, `jobs` and `run` then come from your own file. This is also true if you only change `run`: the filter of your own command still applies. For something completely different, use another name.

It must be in the directory in which you run `gitter`. `gitter` does not look in the directories above, or in the one of `--pwd`.

## Example

The file is written in [TOML](https://toml.io):

```toml
[defaults]
max-depth = 4
sort = "name"

[commands.update]
about = "Pull everything that is clean and behind"
filter = "behind: && !dirty:"
jobs = 8
run = ["git", "pull", "--ff-only"]

[commands.todo]
about = "Find open tasks"
plain = true
run = ["bash", "git grep -n TODO | head -5"]
```

## Defaults

`[defaults]` can set these options:

| Setting | Example | Option |
| --- | --- | --- |
| `max-depth` | `4` | `--max-depth` |
| `info-template` | `"{_repo_}  {_branch_}"` | `--info-template` |
| `sort` | `"name"` | `--sort` |
| `align` | `"never"` | `--align` |

The [common options](options.md) explain them. If an option is set in several places, the first of these counts:

1. the command line
2. the [saved command](#saved-commands)
3. the [variable](options.md#defaults), such as `GITTER_SORT`
4. `[defaults]` in `.gitter/config.toml`
5. `[defaults]` in your own file

There is no default for other options, such as `--filter`, `--pwd` or `--jobs`, because a forgotten one would change where commands run.

## Saved commands

Each `[commands.<NAME>]` is a command for `gitter run <NAME>`. See [save commands](commands.md#save-commands) for how to use them.

| Setting | What it is |
| --- | --- |
| `run` | What you would write after `gitter`, as a list with each argument on its own. Required, but one of the two files is enough. |
| `about` | The text that `gitter run` shows in its list. |
| any of the options below | The [common option](options.md) with this name. |

`run` must start with a command of `gitter`:

```toml
run = ["git", "pull", "--ff-only"]             # a Git command
run = ["exec", "cargo", "test"]                # a program
run = ["bash", "git grep -n TODO | head -5"]   # shell code
run = ["list", "--tree"]                       # another command of gitter
```

It cannot start with `run`, `completion` or `help`. No shell takes the list apart. [Placeholders](placeholders.md) work as usual.

These options take a text or a number:

| Setting | Example |
| --- | --- |
| `pwd` | `"/home/ada/projects"` |
| `max-depth` | `4` |
| `filter` | `"label:backend && !dirty:"` |
| `info-template` | `"{_repo_}  {_branch_}"` |
| `sort` | `"time"` |
| `align`, `show-command`, `show-info` | `"always"` or `"never"` |
| `jobs` | `8` |
| `timeout` | `"30s"` |

These are `true` or `false`: `failed`, `worktrees`, `reverse`, `quiet`, `dry-run`, `fail-fast`, `plain` and `json`.

- Write the long name, without the two hyphens: `max-depth`, not `d`.
- The command must use the option, as on the command line. For example, `list` does not use `quiet`.
- Options that only one command has, such as `--fetch` for `list`, go into `run`: `["list", "--fetch"]`.
- `~` does not work in `pwd`. Write the full path. A relative path starts at the directory in which you run `gitter`.
- `color` cannot be saved.

## If something is wrong

A mistake in one of the files, such as an unknown setting in `[defaults]`, stops every command except `help` and `completion`, so that nothing runs with the wrong options. The message names the file. A wrong option of a saved command is reported when you run that command.

## Files from other people

A saved command can run any program. So before you use `gitter run` in a directory that you got from someone else, look at its `.gitter/config.toml`:

- `gitter run` without a name shows which commands come from that file.
- If it changes one of your own commands, `gitter` says so when it runs: ``Using `update` with the changes in .gitter/config.toml.``
- Its commands never run by themselves, only with `gitter run <NAME>`.

`gitter` does not read such a file in the repositories that it finds, and never takes commands from a [metafile](metafile.md).
