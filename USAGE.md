# Usage

`gitter` discovers Git repositories beneath a workspace directory and runs an operation in each one. Unless overridden with `--pwd`, the current directory is the workspace.

```text
gitter [OPTIONS] <COMMAND>
gitter [OPTIONS] <GIT_ARGS>...
```

Run `gitter --help` or `gitter <COMMAND> --help` for command-line help. See the [changelog](CHANGELOG.md) for what changed in each release.

## Quick start

[Getting started](docs/getting-started.md) shows the first commands and what they print.

## Common options

[Common options](docs/options.md) apply to most commands. The page also explains [sorting and templates](docs/options.md#sorting-and-templates), running in [several repositories at once](docs/options.md#several-at-once), and the [exit status](docs/options.md#exit-status).

## Commands

| Command | What it does |
| --- | --- |
| [`list`](docs/commands.md#list-repositories) | List repositories, briefly, in detail or as JSON |
| [`git`](docs/commands.md#run-git-commands) | Run a Git command in each repository |
| [`exec`](docs/commands.md#run-an-arbitrary-program) | Run any program in each repository |
| [`bash`](docs/commands.md#evaluate-a-bash-snippet) | Evaluate a Bash snippet in each repository |
| [`script`](docs/commands.md#run-a-script-file) | Run a script file in each repository |
| [`run`](docs/commands.md#save-commands) | Run a command that you saved under a name |
| [`tidy`](docs/commands.md#delete-finished-branches) | Show branches that are merged, or delete them |
| [`meta`](docs/metafile.md) | Record your repositories in a file, check them, and clone them again |
| [`completion`](docs/commands.md#generate-shell-completions) | Complete commands with the Tab key |
| [`man`](docs/commands.md#generate-man-pages) | Generate man pages |
| [`help`](docs/commands.md#show-help) | Explain a command or a topic |

## Filter expressions

[Filter expressions](docs/filters.md) choose repositories by name, branch, age, unpushed work and more.

## Placeholders

[Placeholders](docs/placeholders.md) such as `{_name_}` fill in details of each repository in commands, scripts and templates.

## Ignore repositories

[Ignore repositories](docs/ignoring-repositories.md) that `gitter` should never touch, with a `.gitterignore` file. It works like `.gitignore`.

## Configuration file

The [configuration file](docs/configuration.md) sets defaults for options, for all commands or for one, and saves commands that you use often, for you or for one workspace. `gitter run --init` creates it. See the samples: [global](assets/config/global.toml) and [local](assets/config/local.toml).

## More

- [Recipes](docs/recipes.md): commands for common tasks, such as updating everything or searching all code.
- [Troubleshooting](docs/troubleshooting.md): what to do if something does not work as expected.
- [Architecture](docs/architecture.md): how the code is organized, for contributors.
- [Code guide](docs/code-guide.md): the rules for new code, and how to add a command, for contributors.
