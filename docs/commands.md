[Usage guide](README.md)

# All commands

Every command of `gitter`, with each of its forms. A form with `--dry-run` only shows what would happen.

| Command | Short | What it is for |
| --- | --- | --- |
| [`list`](#list) | `ls`, `l` | See your repositories |
| [`git`](#git) | `g`, or nothing | Run a Git command in each |
| [`exec`](#exec) | `e` | Run a program in each |
| [`bash`](#bash) | `b` | Run a line of Bash in each |
| [`script`](#script) | `s` | Run a script file in each |
| [`run`](#run) | | Use saved commands, and set up the configuration |
| [`tidy`](#tidy) | | Delete branches that are merged |
| [`meta`](#meta) | | Record, clone, compare and label repositories |
| [`completion`](#completion) | | Set up the Tab key |
| [`man`](#man) | | Create man pages |
| [`help`](#help) | | Explain a command or a topic |

The tables have the options that belong to one command. Options such as `--filter`, `--max-depth` and `--sort` work with many: see [all options](options.md).

## list

Changes nothing. [More about it](listing.md)

| Command | What it does |
| --- | --- |
| `gitter list` | Lists the repositories, one on each line |
| `gitter list --long`, `-l` | Shows all details of each repository |
| `gitter list --tree` | Shows them as a tree of directories |
| `gitter list --json` | Prints all details as JSON |
| `gitter list --fetch` | Runs `git fetch` first. Goes together with the others |

## git

Changes what the Git command changes. [More about it](running.md#git-commands)

| Command | What it does |
| --- | --- |
| `gitter <ARGS>` | Runs a Git command in each repository, such as `gitter pull` |
| `gitter git <ARGS>` | The same |
| `gitter -- <ARGS>` | The same, and all that follows goes to Git, also options that `gitter` has too |
| `gitter --dry-run <ARGS>` | Shows the commands without running them |

## exec

Changes what the program changes. [More about it](running.md#other-programs)

| Command | What it does |
| --- | --- |
| `gitter exec <PROGRAM> [ARGS]` | Runs a program in each repository |
| `gitter exec --dry-run <PROGRAM> [ARGS]` | Shows the commands without running them |

## bash

Changes what the code changes. [More about it](running.md#a-line-of-bash)

| Command | What it does |
| --- | --- |
| `gitter bash '<CODE>'` | Runs a line of Bash code in each repository |
| `gitter bash --dry-run '<CODE>'` | Shows the commands without running them |

## script

Changes what the script changes. [More about it](running.md#a-script-file)

| Command | What it does |
| --- | --- |
| `gitter script <PATH>` | Runs a script file in each repository |
| `gitter script <PATH> -- <ARGS>` | Gives arguments to the script |
| `gitter script <PATH> --shell <SHELL>`, `-S` | Runs it with `bash`, `elvish`, `fish`, `powershell` or `zsh` |
| `gitter script <PATH> --placeholder`, `-P` | Fills in placeholders such as `{_name_}` in the file first |
| `gitter script <PATH> --dry-run` | Shows the commands without running them |

`git`, `exec`, `bash` and `script` also share options such as `--jobs`, `--timeout`, `--fail-fast`, `--plain` and `--json`: see [how commands run](options.md#how-commands-run).

## run

[Saved commands](configuration.md#saved-commands):

| Command | What it does | What it changes |
| --- | --- | --- |
| `gitter run` | Lists your saved commands | Nothing |
| `gitter run --verbose`, `-v` | Lists them with the full command behind each | Nothing |
| `gitter run <NAME>` | Runs a saved command | What the command changes |
| `gitter run <NAME> -- <ARGS>` | Runs it with more arguments at the end | What the command changes |
| `gitter run <NAME> --verbose` | Shows the full command, and runs it | What the command changes |
| `gitter run <NAME> --dry-run` | Shows what it would do | Nothing |

The [configuration files](configuration.md):

| Command | What it does | What it changes |
| --- | --- | --- |
| `gitter run --init` | Creates your global file | That file, if it does not exist |
| `gitter run --init --local` | Creates one for the current directory | That file, if it does not exist |
| `gitter run --init --dry-run` | Shows what it would write. Works with `--local` too | Nothing |
| `gitter run --check` | Looks for mistakes in both files | Nothing |

## tidy

[More about it](running.md#delete-finished-branches)

| Command | What it does | What it changes |
| --- | --- | --- |
| `gitter tidy` | Shows branches that are merged and can go | Nothing |
| `gitter tidy --delete` | Deletes them | Local branches |
| `gitter tidy --fetch` | Runs `git fetch` first. Works with `--delete` too | What was fetched |

## meta

These use [the metafile](metafile.md), the list of your repositories. All of them take `--file <FILE>`, to use another one.

**Look at it.** These change nothing:

| Command | What it does |
| --- | --- |
| `gitter meta` | The same as `gitter meta status` |
| [`gitter meta status`](metafile.md#compare-status) | Compares the metafile with the repositories on disk |
| `gitter meta status --fetch` | Runs `git fetch` first |
| `gitter meta status --json` | Prints the result as JSON |
| [`gitter meta list`](metafile.md#show-list), `ls` | Lists the recorded repositories |
| `gitter meta list --json` | Prints them as JSON |

**Change it.** These change only the metafile, except `--clone`:

| Command | What it does |
| --- | --- |
| [`gitter meta init`](metafile.md#start-init) | Creates an empty metafile |
| `gitter meta init --force` | Overwrites one that exists |
| [`gitter meta dump`](metafile.md#record-what-is-here-dump) | Records the repositories that are on disk |
| `gitter meta dump --prune` | Also removes entries whose directory no longer exists |
| `gitter meta dump --replace` | Also removes every entry that it does not find |
| [`gitter meta add <URL>`](metafile.md#add-one-or-many-add) | Records a repository |
| `gitter meta add <URL> --path <DIRECTORY>`, `-p` | Puts it in this directory |
| `gitter meta add <URL> --name <NAME>`, `-N` | Gives its directory another name |
| `gitter meta add <URL> --branch <BRANCH>`, `-b` | Records a branch too |
| `gitter meta add <URL> --label <LABELS>` | Gives it labels |
| `gitter meta add <URL> --clone` | Also clones it now |
| [`gitter meta add -`](metafile.md#add-many-repositories) | Records many, from a list on standard input |
| [`gitter meta remove <REPO>...`](metafile.md#forget-remove), `rm` | Forgets repositories, but leaves them on disk |
| [`gitter meta label <LABELS> <REPO>...`](metafile.md#labels) | Gives repositories labels |
| `gitter meta label <LABELS> --filter <EXPRESSION>` | Gives them to all that match a filter |
| `gitter meta unlabel <LABELS> <REPO>...` | Takes labels away. Works with `--filter` too |

**Clone from it.** This changes the workspace:

| Command | What it does |
| --- | --- |
| [`gitter meta sync`](metafile.md#clone-what-is-missing-sync) | Clones the recorded repositories that are missing |
| `gitter meta sync --jobs <N>`, `-j` | Clones `N` at once, instead of 4 |
| `gitter meta sync --no-checkout` | Does not check out the recorded branch |
| `gitter meta sync --filter-blobs` | Gets the contents of old files [only when needed](metafile.md#smaller-clones) |
| `gitter meta sync --depth <N>` | Gets only the last `N` commits |

`--dry-run` works with `init`, `dump`, `add`, `remove`, `label`, `unlabel` and `sync`: `gitter meta sync --dry-run`.

## completion

Changes nothing. [More about it](getting-started.md#the-tab-key)

| Command | What it does |
| --- | --- |
| `gitter completion` | Prints the completions for the shell in `$SHELL` |
| `gitter completion <SHELL>` | Prints them for `bash`, `elvish`, `fish`, `powershell` or `zsh` |

## man

[More about it](getting-started.md#man-pages)

| Command | What it does | What it changes |
| --- | --- | --- |
| `gitter man` | Prints the man page of `gitter` | Nothing |
| `gitter man --write <DIRECTORY>` | Writes the pages of all commands | That directory |
| `gitter man --write <DIRECTORY> --force` | Also replaces pages that differ | That directory |
| `gitter man --write <DIRECTORY> --dry-run` | Shows what it would write | Nothing |

## help

Changes nothing.

| Command | What it does |
| --- | --- |
| `gitter help`, `gitter --help` | Explains `gitter`, with all common options |
| `gitter help <COMMAND>`, `gitter <COMMAND> --help` | Explains a command, such as `gitter help meta sync` |
| `gitter -h`, `gitter <COMMAND> -h` | The same, but shorter |
| `gitter help filters` | Explains [filters](filters.md) |
| `gitter help placeholders` | Lists the [placeholders](placeholders.md) |
| `gitter help config` | Shows where the [configuration files](configuration.md) are, and what they can have |
| `gitter help gitterignore` | Explains [`.gitterignore`](filters.md#ignore-repositories) |
| `gitter help completions` | Explains how to set up [the Tab key](getting-started.md#the-tab-key) |
| `gitter --version`, `-V` | Prints the version |

The help of a command leaves out the common options that it does not accept.
