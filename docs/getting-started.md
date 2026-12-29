[Usage guide](README.md)

# Getting started

[Install `gitter`](../README.md#installation) first. There is nothing to set up.

## 1. See your repositories

Go to a directory with repositories in it, and list them:

```sh
cd ~/work
gitter ls
```

```text
./scratch          main  8c5c2e75  2 h  Ada Lovelace
./apps/web  dirty  main  1d86c6ac  3 d  Ada Lovelace
./libs/api         dev   f2e91f8e  4 d  Ada Lovelace
```

Each line has the path, `dirty` if there are uncommitted changes or new files, the branch, the latest commit, its age and its author.

A path that starts with `./` is below the directory you are in. If that directory is a repository itself, it comes first, with its name alone.

`gitter` looks two levels down. If a repository is deeper, add `-d 4`.

## 2. Find what needs attention

A [filter](filters.md) chooses repositories:

```sh
gitter ls -f 'dirty: || unpushed:'
```

This lists only those with uncommitted or unpushed work. Put filters in single quotes.

## 3. Run a command in all of them

Write a Git command after `gitter`, without the word `git`:

```sh
gitter --dry-run pull   # only show what would run
gitter pull             # run `git pull` in each repository
```

For each repository, you see its line, the command, and what the command prints:

```text
./apps/web  dirty  main  1d86c6ac  3 d  Ada Lovelace
$ git status -s
?? notes.txt
```

Options of `gitter` go **before** the Git command, as everything after it goes to Git:

```sh
gitter -j8 -f 'branch:main' pull   # in 8 repositories at once, only on main
```

For other programs, use `exec`, and for a line of shell code, `bash`:

```sh
gitter exec cargo test
gitter bash 'git status --short | head -5'
```

## 4. Keep what you use often

```sh
gitter run --init
```

This creates a [configuration file](configuration.md). In it, you can change the defaults, such as how deep to look, and [save commands](configuration.md#saved-commands) under a short name.

## Shell setup

This is optional, but it makes typing and looking things up easier.

### The Tab key

Add the line to the startup file of your shell, and open a new terminal:

| Shell | Startup file | Line |
| --- | --- | --- |
| Bash | `~/.bashrc` | `eval "$(gitter completion bash)"` |
| Zsh | `~/.zshrc`, after the line with `compinit` | `eval "$(gitter completion zsh)"` |
| Fish | `~/.config/fish/config.fish` | `gitter completion fish \| source` |
| Elvish | `~/.config/elvish/rc.elv` | `eval (gitter completion elvish \| slurp)` |
| PowerShell | the one that `$PROFILE` names | `gitter completion powershell \| Out-String \| Invoke-Expression` |

The Tab key now completes commands and options. After `gitter run`, it also offers your [saved commands](configuration.md#saved-commands) for the directory you are in. Zsh, Fish, Elvish and PowerShell show what each of them does. In Elvish and PowerShell, this works if no options come before `run`.

Without the name of a shell, `gitter completion` uses the one in `$SHELL`, or else Bash.

#### Use a file instead

For Bash, Zsh and Fish, you can save the completions in a file. The terminal then starts a little faster, but you have to create the file again after each update of `gitter`:

```sh
gitter completion bash > ~/.local/share/bash-completion/completions/gitter
gitter completion zsh > ~/.zfunc/_gitter
gitter completion fish > ~/.config/fish/completions/gitter.fish
```

Create the directory first if it does not exist. Bash needs the package `bash-completion` for this. Zsh needs the line `fpath+=(~/.zfunc)` in `~/.zshrc`, before the one with `compinit`.

### Man pages

```sh
gitter man --write ~/.local/share/man/man1
man gitter
man gitter-meta-sync
```

This writes a page for `gitter` and one for each command, and creates the directory if it does not exist. The name of a page is the command with hyphens: `gitter-meta-sync` for `gitter meta sync`. Aliases such as `ls` have no page, and neither do the topics of `gitter help`, such as `filters`.

**After an update of `gitter`**, run the command again with `--force`.

**If `man` does not find them**, add this line to the startup file of your shell. The colon at the end keeps the other man pages:

```sh
export MANPATH="$HOME/.local/share/man:"
```

| Option | Meaning |
| --- | --- |
| `--write <DIRECTORY>` | Write the pages of all commands to this directory. If it has pages that differ, `gitter` lists them, writes nothing, and exits with status 1 |
| `--force` | Replace pages that differ, such as those of an older version |
| `-n`, `--dry-run` | Show what would be written, without writing it |

Without `--write`, `gitter man` only prints the page of `gitter`. `--write` needs a version after 0.6.1. The pages show the defaults of `gitter`, not those in your [configuration file](configuration.md).

To only have a look, write them to another directory. Its last part must be `man1`, where `man` looks for commands:

```sh
gitter man --write /tmp/gitter-man/man1
MANPATH=/tmp/gitter-man man gitter-list
```

## Next

- [Run commands](running.md): several at once, time limits, and what to do after a failure
- [The metafile](metafile.md): record your repositories, and clone them on another computer
- [Recipes](recipes.md): commands for common tasks
