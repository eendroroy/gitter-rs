[Usage guide](README.md)

# Troubleshooting

| About | Problems |
| --- | --- |
| Finding repositories | [One is not listed](#a-repository-is-not-listed), [none matches the filter](#no-repositories-match-the-filter), [`gitter ls` is slow](#gitter-ls-is-slow) |
| Running commands | [An option does nothing](#an-option-does-nothing-or-git-complains-about-it), [`pull` fails](#pull-fails-in-some-repositories), [status 1](#the-exit-status-is-1-but-nothing-seems-wrong), [`--jobs`](#commands-behave-differently-with---jobs), [Ctrl-C takes long](#gitter-does-not-end-at-once-after-ctrl-c), [not started](#not-started-no-such-file-or-directory), [placeholders](#a-placeholder-stays-as-it-is) |
| Configuration | [A setting does nothing](#a-setting-in-the-configuration-file-does-nothing), [something I did not ask for](#a-command-does-something-that-i-did-not-ask-for), [`invalid configuration`](#every-command-says-invalid-configuration) |
| The metafile | [It is not found](#gitter-meta-finds-no-metafile), [`sync` does not update](#sync-does-not-update-a-repository), [`sync` cannot sign in](#sync-cannot-sign-in) |
| Shell | [The Tab key](#the-tab-key-completes-nothing-or-not-my-saved-commands), [`man`](#man-gitter-finds-no-page) |

## Finding repositories

### A repository is not listed

- **It is too deep.** By default, `gitter` looks two levels down: `libs/api`, but not `work/libs/api`. Try `gitter ls -d 4`. To always look deeper, set `max-depth` in the [configuration file](configuration.md#defaults).
- **It is ignored.** Look for a `.gitterignore` file in the workspace and the directories below it. A name without `/`, such as `legacy`, ignores directories at any depth; write `/legacy` for only one. See [ignore repositories](filters.md#ignore-repositories).
- **It is a linked worktree.** `gitter ls --worktrees` lists them too. See [linked worktrees](options.md#linked-worktrees).
- **`gitter` cannot open it.** A warning then says why, for example because its `.git/config` is damaged.
- **It is in a directory that you may not open.** A warning then names the directory. Change its permissions, or leave it out with `.gitterignore`.
- **It is a submodule.** Those are not found. Use `gitter submodule foreach`.
- **It is behind a symbolic link.** Links to directories are not followed. Start in the real directory with `--pwd`.

### "No repositories match the filter"

- `path:` compares the directory that contains the repository, not the whole path. For `services/api`, write `path:services/`, or `path:services/ && name:api`.
- Text must match completely, unless it has a `+`: `name:api` does not match `api-client`, but `name:api+` does.
- `ahead:` and `behind:` never match a branch without an upstream (`unpushed:` does), and `behind:` only knows what was fetched last. Run `gitter fetch` first, or `gitter ls --fetch`.
- `active:` never matches a repository without commits, and `gitter` warns about those.

In a shell, put the filter in single quotes. Otherwise the shell takes `|`, `&`, `!`, `<` and `>` for itself. See [filter expressions](filters.md).

### `gitter ls` is slow

To find uncommitted changes, `gitter` looks at all files of each repository. In very large ones, leave `{_dirty_}` out of the line, once with `-t` or always in the [configuration file](configuration.md):

```toml
[defaults]
info-template = "{_repo_}  {_branch:n_}  {_hash:8_}  {_time:r_}  {_author:n_}"
```

## Running commands

### An option does nothing, or Git complains about it

Everything after the first word of a Git command goes to Git. Write options of `gitter` before it:

```sh
gitter -j4 fetch    # gitter: four repositories at once
gitter fetch -j4    # Git gets -j4
```

Before a Git command, `gitter` accepts its own options and those that Git has there, such as `--no-pager`. Any other option is an error. If your version of Git has a new one, use `gitter git --new-option log`.

The same is true for the program of `gitter exec`. If Git needs an option that `gitter` also has, put `--` before the Git arguments: `gitter -- -c color.ui=never log -1`.

### `pull` fails in some repositories

`There is no tracking information for the current branch` means that the branch has no upstream. Leave those repositories out with `gitter -f 'behind:' pull`, after a `gitter fetch`, or set an upstream in them.

### The exit status is 1, but nothing seems wrong

If the command ends with another status than 0 in any repository, `gitter` ends with status 1. Some programs do that to answer a question: `grep` without a match, or `git diff --quiet` with changes. If that is fine, say so in a snippet:

```sh
gitter bash 'grep -rn TODO src || true'
```

See [exit status](running.md#exit-status).

### Commands behave differently with `--jobs`

With `--jobs`, commands get no input and do not write to the terminal directly. So they cannot ask for a password, and most leave out colors and progress bars. Run them without `--jobs`, use an SSH agent or a Git credential helper, or turn on the colors of the program: `gitter -j8 -- -c color.ui=always status`.

### `gitter` does not end at once after Ctrl-C

`Waiting for 2 programs to end` means that commands are still cleaning up, or ignore Ctrl-C. `gitter` waits for them, so that nothing goes on without it. Press Ctrl-C again to stop them now. See [how long it waits](running.md#stop-gitter).

### `not started: No such file or directory`

The program does not exist, or is not in your `PATH`. Aliases and functions of your shell are not programs, so `gitter exec` cannot run them. Shell syntax, such as `*`, `|` or `$HOME` in quotes, needs a shell too: use `gitter bash` or `gitter script`.

### A placeholder stays as it is

`gitter` does not know it. Look for the right spelling in `gitter help placeholders`. In a script file, placeholders are only filled in with `--placeholder`.

## Configuration

### A setting in the configuration file does nothing

- `gitter help config` shows which files `gitter` looks for, and whether they are there.
- The local file only counts in its own directory, not in those below it, and not with `--pwd`.
- A new local file has the usual defaults, which come before the ones in your global file. Delete the lines that the global file should decide.
- Something else comes first: an option, a saved command, the local file, or a [default for one command](configuration.md#defaults-for-one-command). A `sort` below `[defaults.list]` comes before the one below `[defaults]`. See [which value counts](configuration.md#which-value-counts).
- `[local.config]` only counts in the local file.

### A command does something that I did not ask for

It may be a default from a configuration file. Try it with `--no-defaults`, such as `gitter --no-defaults ls`, which ignores all of them. If that helps, look for the setting below `[defaults]` or `[defaults.<COMMAND>]`, in your own file and in `.gitter/config.toml`.

A Git command that should ask something, but fails or ends at once, may have `jobs` or `timeout` as a default: commands get no input then.

### Every command says `invalid configuration`

There is a mistake in a configuration file: the global one, or `.gitter/config.toml` in the current directory. The message names the file and the first problem. `gitter run --check` [lists all of them](configuration.md#check-your-files). If it is about `ignore-global`, move that line below `[local.config]`: up to version 0.6.1, it was at the top of the file. If it is about `fetch` or `file` in `.gitter/config.toml`, move that line to your global file: these [do not work in a local one](configuration.md#files-from-other-people). `gitter help config` and `gitter --version` still work, and `help config` shows what the files can have. See [configuration file](configuration.md).

## The metafile

### `gitter meta` finds no metafile

It looks for `.gitter.meta.toml`, or the `file` below `[defaults.meta]` in your configuration file, in the current directory, or in the one of `--pwd`, but not in the directories above. Go to the workspace, or name the file with `--file`. To create one, run `gitter meta dump`.

### `sync` does not update a repository

`gitter meta sync` only clones what is missing. Update the others with `gitter pull`.

### `sync` cannot sign in

The metafile has no [passwords](metafile.md#passwords), and several clones run at once, so Git should not have to ask for one. Use a credential helper or SSH. To see whether it works, try `git ls-remote <URL>` in a terminal: it must not ask for anything.

## Shell

### The Tab key completes nothing, or not my saved commands

- The completions are not loaded. Add the [line for your shell](getting-started.md#the-tab-key) to its startup file, and open a new terminal.
- They are from an older version. If you saved them in a file, create it again.
- The `gitter` that you type is an older version. It is asked for the names of the saved commands, so it has to be 0.6.0 or newer. `gitter --version` shows which one it is, and `which -a gitter` whether there are several.
- There are none here. `gitter run` lists the saved commands for the current directory.

### `man gitter` finds no page

- The pages are not there yet. [Generate them](getting-started.md#man-pages) with `gitter man --write ~/.local/share/man/man1`. The directory has to end in `man1`.
- `man` does not look there. `man -w` shows where it looks, and the line with `MANPATH` in [the same section](getting-started.md#man-pages) adds the directory.
- `gitter man` says that `man` is not a git command: your `gitter` is 0.6.0 or older, which passes it to Git. If it does not know `--write`, it is 0.6.1, where the command is `gitter man ~/.local/share/man/man1`.

## Something else

Please [open an issue](https://github.com/eendroroy/gitter-rs/issues/new/choose) with the command, what it printed, and the output of `gitter --version`. Report security problems as the [security policy](../SECURITY.md) describes, not in an issue.
