[Usage guide](../USAGE.md)

# Configuration file

`gitter` works without a configuration file. With one, you can change the [defaults](#defaults) of some options, and [save commands](#saved-commands) under a name.

## Where it is

| System | File |
| --- | --- |
| Linux and macOS | `~/.config/gitter/config.toml` |
| Windows | `%APPDATA%\gitter\config.toml` |
| Any, if `XDG_CONFIG_HOME` is set | `$XDG_CONFIG_HOME/gitter/config.toml` |

`XDG_CONFIG_HOME` must be an absolute path; otherwise it is ignored. To see the path on your computer, and a summary of this page:

```sh
gitter help config
```

`gitter` does not create the file. On Linux and macOS, you can do so with:

```sh
mkdir -p ~/.config/gitter
touch ~/.config/gitter/config.toml
```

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
4. `[defaults]` in the file

There is no default for other options, such as `--filter`, `--pwd` or `--jobs`, because a forgotten one would change where commands run.

## Saved commands

Each `[commands.<NAME>]` is a command for `gitter run <NAME>`. See [save commands](commands.md#save-commands) for how to use them.

| Setting | What it is |
| --- | --- |
| `run` | What you would write after `gitter`, as a list with each argument on its own. Required. |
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

A mistake in the file, such as an unknown setting in `[defaults]`, stops every command except `help` and `completion`, so that nothing runs with the wrong options. The message names the file. A wrong option of a saved command is reported when you run that command.

## Why not in the workspace

`gitter` never reads defaults or commands from a workspace or a [metafile](metafile.md), as those can come from someone else. Only your own file can add commands.
