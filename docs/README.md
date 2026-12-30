# Usage guide

`gitter` finds the Git repositories in a directory, and does something in each of them. That directory is called the **workspace**. It is the one you are in, unless you name another with `-C`.

New here? Read [getting started](getting-started.md). It takes five minutes.

## What do you want to do?

| I want to | Read |
| --- | --- |
| See my repositories, and what is not committed or pushed | [List repositories](listing.md) |
| Run Git, a program or a script in all of them | [Run commands](running.md) |
| Do it only in some of them | [Filters](filters.md) |
| Never see some of them at all | [Ignore repositories](filters.md#ignore-repositories) |
| Give a long command a short name | [Saved commands](configuration.md#saved-commands) |
| Delete branches that are merged | [Delete finished branches](running.md#delete-finished-branches) |
| Clone the same repositories on another computer, or group them with labels | [The metafile](metafile.md) |
| Change what `gitter` does by default | [Configuration file](configuration.md) |
| Use the Tab key and `man` | [Shell setup](getting-started.md#shell-setup) |
| Copy a command for a common task | [Recipes](recipes.md) |
| Find out why something does not work | [Troubleshooting](troubleshooting.md) |

## Look something up

- **[All commands](commands.md)**: every command and each of its forms on one page
- [All options](options.md), and how to sort and change the output
- [Filters](filters.md), such as `dirty:` and `branch:main`
- [Placeholders](placeholders.md), such as `{_name_}`
- [Exit status](running.md#exit-status), and what counts as a failure
- [Changelog](../CHANGELOG.md): what is new in each version

`gitter help` shows the commands. `gitter help list` explains one of them, and `gitter help filters` a topic.

## Work on gitter itself

- [Contributing](../CONTRIBUTING.md): the setup, the checks and pull requests
- [Architecture](architecture.md): how the code is organized
- [Code guide](code-guide.md): the rules for new code
- [Develop a new command](new-command.md): step by step, and which logic goes where
