# Usage guide

`gitter` finds the Git repositories in a directory, and does something in each of them. That directory is called the **workspace**. It is the one you are in, unless you name another with `-C`.

New here? Read [getting started](getting-started.md). It takes five minutes.

| I want to | Read |
| --- | --- |
| See my repositories, and what is not committed or pushed | [List repositories](listing.md) |
| Run Git, a program or a script in all of them | [Run commands](running.md) |
| Do it only in some of them, or never in others | [Filters](filters.md) and [`.gitterignore`](filters.md#ignore-repositories) |
| See in which of them a file, a setting or a version differs | [Compare the results](running.md#compare-the-results) |
| Delete branches that are merged | [Delete finished branches](running.md#delete-finished-branches) |
| Clone the same repositories elsewhere, or group them with labels | [The metafile](metafile.md) |
| Change the defaults, or give a long command a short name | [Configuration file](configuration.md) |
| Copy a command for a common task | [Recipes](recipes.md) |
| Find out why something does not work | [Troubleshooting](troubleshooting.md) |
| Look up a command or an option | [Commands and options](commands.md) |
| Look up a placeholder such as `{_name_}` | [Placeholders](placeholders.md) |

`gitter help` shows the commands, `gitter help list` explains one of them, and `gitter help filters` a topic.

To work on `gitter` itself, start with [contributing](../CONTRIBUTING.md). Then see the [architecture](architecture.md), the [code guide](code-guide.md), and [how to extend gitter](extending.md).
