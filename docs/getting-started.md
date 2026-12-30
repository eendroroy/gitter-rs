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

Each line has the path, `dirty` if there are uncommitted changes or new files, the branch, the latest commit, its age and its author. If the directory you are in is a repository itself, it comes first, with its name alone.

`gitter` looks two levels down. If a repository is deeper, add `-d 4`.

## 2. Find what needs attention

A [filter](filters.md) chooses repositories. This one lists only those with uncommitted or unpushed work:

```sh
gitter ls -f 'dirty: || unpushed:'
```

Put filters in single quotes.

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

For other programs, use `exec`, also for a line of shell code:

```sh
gitter exec cargo test
gitter exec bash -c 'git status --short | head -5'
```

## 4. Keep what you use often

```sh
gitter run --init
```

This creates a [configuration file](configuration.md), in which you can change the defaults and save commands under a short name.

## Shell setup

This is optional.

### The Tab key

Add the line to the startup file of your shell, and open a new terminal:

| Shell | Startup file | Line |
| --- | --- | --- |
| Bash | `~/.bashrc` | `eval "$(gitter completion bash)"` |
| Zsh | `~/.zshrc`, after the line with `compinit` | `eval "$(gitter completion zsh)"` |
| Fish | `~/.config/fish/config.fish` | `gitter completion fish \| source` |
| Elvish | `~/.config/elvish/rc.elv` | `eval (gitter completion elvish \| slurp)` |
| PowerShell | the one that `$PROFILE` names | `gitter completion powershell \| Out-String \| Invoke-Expression` |

The Tab key now completes commands and options, and after `gitter run` also your [saved commands](configuration.md#saved-commands). In Elvish and PowerShell, those are only offered if no options come before `run`.

For Bash, Zsh and Fish, you can use a file instead. The terminal then starts a little faster, but you have to create the file again after each update of `gitter`. Create its directory first if it does not exist:

```sh
gitter completion bash > ~/.local/share/bash-completion/completions/gitter
gitter completion zsh > ~/.zfunc/_gitter
gitter completion fish > ~/.config/fish/completions/gitter.fish
```

Bash needs the package `bash-completion` for this. Zsh needs the line `fpath+=(~/.zfunc)` in `~/.zshrc`, before the one with `compinit`.

### Man pages

```sh
gitter man --write ~/.local/share/man/man1
man gitter
man gitter-meta-sync
```

This writes a page for `gitter` and one for each command, and creates the directory if it does not exist. Its last part must be `man1`. Aliases such as `ls` and topics such as `filters` have no page.

- **After an update of `gitter`**, run the command again with `--force`. Without it, `gitter` lists the pages that differ, writes nothing, and exits with status 1.
- **If `man` does not find them**, add this line to the startup file of your shell. The colon at the end keeps the other man pages:

  ```sh
  export MANPATH="$HOME/.local/share/man:"
  ```

- `--dry-run` shows what would be written. Without `--write`, `gitter man` only prints the page of `gitter`.
- The pages show the defaults of `gitter`, not those in your configuration file.
- `--write` needs a version after 0.6.1.

## Next

- [Run commands](running.md): several at once, time limits, and what to do after a failure
- [The metafile](metafile.md): record your repositories, and clone them on another computer
- [Recipes](recipes.md): commands for common tasks
