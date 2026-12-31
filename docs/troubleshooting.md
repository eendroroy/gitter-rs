[Usage guide](README.md)

# Troubleshooting

## Finding repositories

### A repository is not listed

- **It is too deep.** By default, `gitter` looks two levels down: `libs/api`, but not `work/libs/api`. Try `gitter ls -d 4`. To always look deeper, set `max-depth` in the [configuration file](configuration.md#defaults).
- **It is ignored.** Look for a [`.gitterignore`](filters.md#ignore-repositories) file in the workspace and the directories below it. A name without `/`, such as `legacy`, ignores directories at any depth.
- **It is a linked worktree.** [`gitter ls --worktrees`](listing.md#linked-worktrees) lists them too.
- **It cannot be opened**, or the directory that it is in. A warning then says why.
- **It is a submodule.** Those are not found. Use `gitter submodule foreach`.
- **It is behind a symbolic link.** Links to directories are not followed. Start in the real directory with `--pwd`.

### "No repositories match the filter"

- `path:` compares the directory that contains the repository, not the whole path. For `services/api`, write `path:services/ && name:api`.
- Text must match completely, unless it has a `+`: `name:api` does not match `api-client`, but `name:api+` does.
- `ahead:` and `behind:` never match a branch without an upstream (`unpushed:` does), and only know what was fetched last. Try `gitter ls --fetch`.
- `active:` never matches a repository without commits.
- The filter must be in single quotes. See [filters](filters.md).

### `gitter ls` is slow

To find uncommitted changes, `gitter` looks at all files of each repository. In very large ones, leave `{_dirty_}` and `{_changes_}` out of the line, once with `-t` or always in the [configuration file](configuration.md):

```toml
[defaults]
info-template = "{_repo_}  {_branch:n_}  {_hash:8_}  {_time:r_}  {_author:n_}"
```

## Running commands

### An option does nothing, or Git complains about it

Everything after the first word of a Git command goes to Git: `gitter fetch -j4` gives `-j4` to Git, and `gitter -j4 fetch` to `gitter`. The same is true for the program of `gitter exec`. See [where options go](commands.md#where-options-go).

Before a Git command, `gitter` accepts its own options and those that Git has there, such as `--no-pager`. If your version of Git has a new one, use `gitter git --new-option log`. If both have the option, put `--` before the Git arguments: `gitter -- -c color.ui=never log -1`.

### `pull` fails in some repositories

`There is no tracking information for the current branch` means that the branch has no upstream. Set one, or leave those repositories out with `gitter -f 'behind:' pull`, after a `gitter fetch`.

### The exit status is 1, but nothing seems wrong

The command ended with another status than 0 in a repository. Some programs do that to answer a question, such as `grep` without a match. See [exit status](running.md#exit-status).

### Commands behave differently with `--jobs`

They get no input and do not write to the terminal directly. So they cannot ask for a password, and most leave out colors and progress bars. [Run in several at once](running.md#run-in-several-at-once) says what you can do.

### `gitter` does not end at once after Ctrl-C

`Waiting for 2 programs to end` means that commands are still cleaning up, or ignore Ctrl-C. Press it again to stop them now. See [how long it waits](running.md#stop-gitter).

### `not started: No such file or directory`

The program does not exist, or is not in your `PATH`. Aliases, functions and syntax of your shell, such as `*`, `|` or `$HOME` in quotes, do not work with `gitter exec`. Use [`gitter exec bash -c '<CODE>'`](running.md#shell-code), also with another shell, or `gitter script`.

### A placeholder stays as it is

`gitter` does not know it. Look for the right spelling in `gitter help placeholders`. In a script file, placeholders are only filled in with `--placeholder`.

## Configuration

### A setting in the configuration file does nothing

- `gitter help config` shows which files `gitter` looks for, and whether they are there.
- The local file only counts in its own directory, not in those below it, and not with `--pwd`. `[local.config]` only counts in the local file.
- Something else [comes first](configuration.md#which-value-counts): an option, a saved command, a default for one command, or the local file. A new local file has the usual defaults, so delete the lines that the global file should decide.

### Trees or the progress bar show boxes or question marks

Your terminal or its font lacks these characters. [Turn Unicode off](configuration.md#without-unicode).

### A command does something that I did not ask for

It may be a default from a configuration file. Try it with `--no-defaults`. If that helps, look for the setting in your own file and in `.gitter/config.toml`.

A Git command that should ask something, but fails or ends at once, may have `jobs` or `timeout` as a default: commands get no input then.

### Every command says `invalid configuration`

There is a mistake in a configuration file. `gitter run --check` [lists all of them](configuration.md#check-your-files). Two are easy to fix:

- `ignore-global` belongs below `[local.config]`. Up to version 0.6.1, it was at the top of the file.
- `fetch = true` and the `file` of `meta` only work in your global file, [not in `.gitter/config.toml`](configuration.md#files-from-other-people).

## The metafile

### `gitter meta` finds no metafile

It looks in the current directory, or in the one of `--pwd`, but not in the directories above. Go to the workspace, or name [the file](metafile.md#the-file) with `--file`. To create one, run `gitter meta dump`.

### `sync` does not update a repository

`gitter meta sync` only clones what is missing. Update the others with `gitter pull`. If one is `wrong-remote`, because its address in the metafile has changed, `--update-urls` [gives it the new one](metafile.md#update-addresses).

### `sync` cannot sign in

Several clones run at once, so Git cannot ask for a password, and the metafile has none. Use a [credential helper or SSH](metafile.md#passwords). To see whether it works, try `git ls-remote <URL>` in a terminal: it must not ask for anything.

## Shell

### The Tab key completes nothing, or not my saved commands

- The completions are not loaded. Add the [line for your shell](getting-started.md#the-tab-key) to its startup file, and open a new terminal.
- They are from an older version. If you saved them in a file, create it again.
- The `gitter` that you type is older than 0.6.0. `gitter --version` shows which one it is, and `which -a gitter` whether there are several.
- There are none here. `gitter run` lists the saved commands for the current directory.

### `man gitter` finds no page

- The pages are not there yet, or `man` does not look there. See [man pages](getting-started.md#man-pages). `man -w` shows where it looks.
- `gitter man` says that `man` is not a git command: your `gitter` is 0.6.0 or older. If it does not know `--write`, it is 0.6.1, where the command is `gitter man ~/.local/share/man/man1`.

## Something else

Please [open an issue](https://github.com/eendroroy/gitter-rs/issues/new/choose) with the command, what it printed, and the output of `gitter --version`. Report security problems as the [security policy](../SECURITY.md) describes, not in an issue.
