# Usage guide

`gitter` discovers Git repositories beneath a workspace directory and runs an operation in each one. Unless overridden with `--pwd`, the current directory is the workspace.

```text
gitter [OPTIONS] <COMMAND>
gitter [OPTIONS] <GIT_ARGS>...
```

Run `gitter --help` or `gitter <COMMAND> --help` for command-line help. See the [changelog](../CHANGELOG.md) for what changed in each release.

## Quick start

[Getting started](getting-started.md) shows the first commands and what they print.

## Common options

[Common options](options.md) apply to most commands. The page also explains [sorting and templates](options.md#sorting-and-templates), running in [several repositories at once](options.md#several-at-once), and the [exit status](options.md#exit-status).

## Commands

[All commands](command-list.md) shows the main forms of each command, and what they change. Two pages explain them:

- [Commands](commands.md): list repositories, run commands, programs and scripts in them, save commands, and delete finished branches.
- [Metafile](metafile.md): record your repositories in a file, check them, and clone them again.

## Filter expressions

[Filter expressions](filters.md) choose repositories by name, branch, age, unpushed work and more.

## Placeholders

[Placeholders](placeholders.md) such as `{_name_}` fill in details of each repository in commands, scripts and templates.

## Ignore repositories

[Ignore repositories](ignoring-repositories.md) that `gitter` should never touch, with a `.gitterignore` file. It works like `.gitignore`.

## Configuration file

The [configuration file](configuration.md) sets defaults for options, for all commands or for one, and saves commands that you use often, for you or for one workspace. `gitter run --init` creates it. See the samples: [global](../assets/config/global.toml) and [local](../assets/config/local.toml).

## More

- [Recipes](recipes.md): commands for common tasks, such as updating everything or searching all code.
- [Troubleshooting](troubleshooting.md): what to do if something does not work as expected.
- [Architecture](architecture.md): how the code is organized, for contributors.
- [Code guide](code-guide.md): the rules for new code, and how to add a command, for contributors.
