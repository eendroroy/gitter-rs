[Usage guide](README.md)

# Run commands

`gitter` runs the same thing in each repository of the workspace:

| You want to run | Write |
| --- | --- |
| [A Git command](#git-commands) | `gitter status --short` |
| [Another program](#other-programs) | `gitter exec cargo test` |
| [A line of Bash](#a-line-of-bash) | `gitter bash 'git status --short \| head -5'` |
| [A script file](#a-script-file) | `gitter script ./maintenance.sh` |

Three things are the same for all of them:

- **Try it first.** `--dry-run`, or `-n`, shows what would run without running it: `gitter -n pull`.
- **Choose the repositories** with a [filter](filters.md): `gitter -f 'branch:main' pull`.
- **Options of `gitter` come first.** All that follows the Git command, the program or the code belongs to it: `gitter -j4 fetch` fetches in four repositories at once, while `gitter fetch -j4` gives `-j4` to Git. See [where options go](options.md#where-options-go).

[Placeholders](placeholders.md) such as `{_name_}` stand for details of each repository.

This page also explains the [exit status](#exit-status), and how to [delete finished branches](#delete-finished-branches).

## Git commands

Leave out the word `git`, or write it, or its alias `g`. These are the same:

```sh
gitter status --short
gitter git status --short
gitter g status --short
```

**If Git and `gitter` have the same option**, put `--` before the Git arguments. This matters most for `-c` and `-C`. Without `--`, `-c` is `--show-command`, and `-C` is the workspace, also after `gitter git`:

```sh
gitter -- -c color.ui=never log -1
gitter -- -C src status --short
```

**If you mistype a command**, such as `gitter lst`, nothing runs and `gitter` suggests the right one. This happens if the word is not a command of Git, but looks like one of `gitter`. It is the same for options, such as `--dryrun`. `gitter git lst` and `gitter -- lst` pass everything to Git in any case.

## Other programs

```sh
gitter exec cargo test
gitter e echo '{_name_} is in {_path:a_}'
gitter exec -f 'name:service+' cargo test --workspace
```

`exec` runs a program in each repository. `e` is short for it. All that follows the name of the program goes to it, also flags that `gitter` has too: `gitter exec head -n 5 README.md`.

`exec` starts the program itself, without a shell. For `*`, `|` or `$HOME`, use `bash` or `script`.

## A line of Bash

```sh
gitter bash 'git status --short | head -5'
gitter b 'printf "%s\n" "{_name_}"'
```

`bash` runs the code with `bash -c` in each repository. `b` is short for it. Write options of `gitter` before the code. For longer code or another shell, use a script file.

## A script file

```sh
gitter script ./maintenance.sh
gitter s ./maintenance.sh --shell zsh
gitter script ./release.sh -S bash -- 1.2.0 '{_name_}' --force
```

`script` runs the file in the directory of each repository. `s` is short for it.

| Option | Meaning |
| --- | --- |
| `-S`, `--shell <SHELL>` | `bash`, `elvish`, `fish`, `powershell` or `zsh`. Without it, the one in `$SHELL`, or else Bash |
| `-P`, `--placeholder` | Fill in placeholders in the file before it runs. Without it, the file runs as it is |
| `-- <ARGS>` | Arguments for the script. After `--`, they are not mistaken for options of `gitter` |

The arguments can have placeholders, with or without `--placeholder`. The script gets the values as plain text: in `$1`, `$2` and so on for Bash and Zsh, in `$argv` for Fish, and in `$args` for Elvish and PowerShell. With `--placeholder`, PowerShell takes arguments only by position, not by name (`-Name value`).

## Choose what is printed

For each repository, `gitter` prints its line, the command after `$`, and what the command prints. An empty line separates them, except in a dry run and with `-q`.

| Option | What it does |
| --- | --- |
| `--plain` | Prints only what the commands print, for example to pass it on: `gitter --plain exec cat VERSION \| sort -u` |
| `-i never` | Leaves out the line about the repository |
| `-c never` | Leaves out the command |
| `-q` | Leaves out what the command prints to standard output. Its errors, the line and the command stay |
| `--json` | Prints [the results as JSON](#get-the-results-as-json) |

`--plain` is short for `-i never -c never`. If you also give one of these, that one decides: `--plain -i always` hides only the commands. A dry run still shows the commands.

You can copy the command after `$`: it is quoted for shells such as `sh`, `bash` and `zsh`. It shows the values of placeholders as plain text, even inside code for a shell. So check it before you paste it if a name may contain special characters.

## Run in several at once

```sh
gitter -j8 fetch
gitter exec -j4 cargo test
```

With `-j` or `--jobs`, commands run in several repositories at the same time. The results still come in the usual order, and are not mixed up. So a repository is shown when its command and those of all before it are done.

- **No input:** the commands cannot ask for anything, such as a password. Run those that do without `--jobs`.
- **No colors:** the commands do not write to the terminal directly, so most leave out colors and progress bars. To get the colors of Git: `gitter -j8 -- -c color.ui=always status`.
- **Not always faster:** programs that use the whole computer by themselves, such as builds, may take as long as before.

## Set a time limit

```sh
gitter --timeout 30s fetch
gitter --timeout 5mi -j4 exec cargo test
```

```text
failed  ./libs/api  stopped after 30s
4 ok, 1 failed
```

A command that takes longer is stopped, and the other repositories go on. The limit is for each repository, not for the whole run. The units are `s`, `mi`, `h`, `d`, `mo` and `y`, and can be combined: `1h30mi`.

The programs that the command started are stopped too. On Linux and macOS, they are first asked to end, which lets Git remove its lock files, and are forced to after 2 seconds. On Windows, they are always forced to. As with `--jobs`, commands get no input, and their output appears once they have ended.

## If a command fails

The other repositories still run. At the end, `gitter` lists the failures, and exits with status 1:

```text
failed  ./libs/api  exit status 1
failed  ./tools/x   not started: No such file or directory
4 ok, 2 failed
```

To stop at the first failure instead, add `--fail-fast`. No further repositories are started then, and the total says how many were skipped: `2 ok, 3 skipped, 1 failed`. With `--jobs`, commands that already run may finish, so there can be more than one failure.

See below what counts as a [failure](#exit-status).

### Run again where it failed

`--failed` selects the repositories in which the last command failed, or was skipped because of `--fail-fast`:

```sh
gitter -j8 pull
gitter ls --failed      # where did it fail?
gitter --failed pull    # try again, only there
```

- The last command is the last `git`, `exec`, `bash` or `script` in the same workspace, whatever it ran. `gitter` says when that was. A dry run, `list` and `meta` do not count.
- If nothing failed, there is nothing to repeat, and `--failed` is an error. It never runs everywhere instead.
- `--failed` works together with `--filter`. Repositories that the filter leaves out are still remembered.
- With `--fetch`, `list` and `tidy` fetch only in these repositories.
- The paths are saved in `$XDG_STATE_HOME/gitter`, or else in `~/.local/state/gitter` on Linux and macOS and `%LOCALAPPDATA%\gitter` on Windows, never in the workspace.

## Stop gitter

Ctrl-C stops `gitter` and the commands that run. So does `kill` on Linux and macOS, also from a service manager or a CI job. The next repositories are not started.

On Linux and macOS, `gitter` ends last: it waits until its commands and the programs that they started have ended. They can clean up by themselves, as Git does with its lock files. What does not end in time is forced to:

| Stopped by | Time to clean up |
| --- | --- |
| Ctrl-C | 10 seconds, and then 5 more after they are asked again. Press Ctrl-C again if you do not want to wait |
| `kill`, a closed terminal, or output that nobody reads any more, as with `\| head` | 5 seconds, or up to 10 for a closed terminal |

- A program that a command has left in the background on purpose, such as a server or an editor, goes on once that command has ended.
- In some sandboxes, `gitter` may not see which programs run. It then stops only the commands themselves, and says so: `cannot find out which programs run`. What they have started may go on.
- `kill -9` ends `gitter` at once, so its commands go on. Use `kill` without an option. On Windows, commands also go on if `gitter` is ended from outside.

## Exit status

| Status | Meaning |
| --- | --- |
| `0` | Everything worked, or there was nothing to do |
| `1` | A command failed in a repository, `meta` found a problem, or `gitter` could not do its work, for example because a script file does not exist |
| `2` | The options or arguments are wrong, including an invalid filter or sort order, or there is a mistake in a configuration file. Nothing was run |

Good to know:

- **One failure is enough.** `git`, `exec`, `bash` and `script` run in all selected repositories, and exit with status 1 if the command failed or could not be started in any of them.
- **A status can be an answer.** `grep` without a match and `git diff --quiet` with changes also end with status 1, and so count as failed. If that is fine, say so: `gitter bash 'grep -rn TODO src || true'`.
- **No repositories is not a failure.** If none is found, or none matches the filter, `gitter` says so on standard error and exits with status 0.
- **Wrong options come first.** If the filter is invalid and the script does not exist, `gitter` reports the filter, with status 2. It has not looked for the script yet.
- **A dry run** does not run the command, so it reports no failures of commands.
- **For `meta status` and `meta sync`**, see [what counts as a problem](metafile.md#what-the-rows-mean).

Results go to standard output. Notes, totals, warnings and errors go to standard error, so you can pass on the results alone.

### Repositories that cannot be opened

`gitter` cannot open some repositories, for example if `.git/config` is damaged, or if they use an extension of Git that it does not know:

```text
failed  ./tools/new  cannot be opened: unsupported extension name extensions.example
```

It is the same for a repository that `gitter` crashes on, because of a mistake in `gitter`. The lines before say where, so please [report it](troubleshooting.md#something-else) with them:

```text
failed  ./odd  made gitter crash (please report it)
```

They never stop the others, not even with `--fail-fast`:

| Where | What happens | Status |
| --- | --- | --- |
| `git`, `exec`, `bash`, `script`, `tidy` | They count as failed, also in a dry run | 1 |
| `list` | A warning | 0 |
| With `--filter` | A warning, and nothing runs in them, as the filter cannot be checked | Not changed |

### Directories that cannot be opened

If `gitter` cannot open a directory while it looks for repositories, there is only a warning, as nobody knows what is in there. It is the same for a repository whose `.git` it cannot open. The exit status stays the same. To leave out such a directory, name it in [`.gitterignore`](filters.md#ignore-repositories):

```text
warning: ./private cannot be opened: Permission denied
  tip: to leave out such directories, name them in .gitterignore
```

If it cannot open the workspace itself, it stops with status 1.

## Get the results as JSON

With `--json`, you get one array instead of text, once all commands have ended:

```sh
gitter --json rev-parse HEAD
gitter exec --json cargo test
```

```json
[
  {
    "command": "git rev-parse HEAD",
    "error": null,
    "path": "libs/api",
    "status": 0,
    "stderr": "",
    "stdout": "f2e91f8e0c5b7f3f0a9d1c1b2a3948576a6b7c8d\n"
  }
]
```

There is an entry for each repository, in the usual order:

| Field | What it is |
| --- | --- |
| `path` | The path of the repository, as in [`list --json`](listing.md#as-json) |
| `command` | What ran. [Passwords](metafile.md#passwords) in addresses from placeholders are left out |
| `status` | The exit status, or `null` if there is none |
| `error` | Why there is no `status`: `not started: …`, `signal 9 (SIGKILL)`, or `skipped` after a failure with `--fail-fast`. Otherwise `null`, also in a dry run |
| `stdout`, `stderr` | What the command printed. `stdout` is `null` with `--quiet`. Bytes that are not UTF-8 are replaced by `\ufffd` |

A repository that `gitter` [cannot open](#repositories-that-cannot-be-opened) has its entry at the end. `error` has the reason, also in a dry run, and everything else but `path` is `null`.

Nothing else goes to standard output. `gitter` still exits with status 1 if a command failed, and commands get no input. `--info-template`, `--align`, `--show-info` and `--show-command` cannot be used with it.

## Delete finished branches

`tidy` finds local branches that are merged and can go. It only shows them, unless you add `--delete`:

```sh
gitter tidy             # show them
gitter tidy --delete    # delete them
```

```text
delete  ./apps/web  fix/login    1d86c6ac52f0  merged into origin/main
keep    ./libs/api  feature/old  f2e91f8e0c5b  upstream is gone, 2 commits not merged
1 to delete, 1 to keep (dry run, nothing changed)
```

| Word | What it means | What you can do |
| --- | --- | --- |
| `delete` | All commits of the branch are in the default branch of its remote, such as `origin/main`. This also finds a branch that still exists on the remote, or that has no commits of its own yet | To get a deleted branch back, use the commit that is shown: `git branch fix/login 1d86c6ac52f0` |
| `keep` | The branch was deleted on the remote, but some of its commits are not in the default branch. That can be a squash merge, or work that exists nowhere else. Git cannot tell them apart, so `tidy` never deletes these | Check them, and delete them with `git branch -D` |
| `skip` | Git does not know the default branch of the remote | Run `git remote set-head origin --auto` in that repository, which asks the remote |

`tidy` never touches:

- the default branch
- a branch that a working tree is on, also a [linked one](https://git-scm.com/docs/git-worktree)
- repositories without a remote
- anything on the remote

### Fetch first

`tidy` compares with what was fetched last. `gitter tidy --fetch` [fetches first](listing.md#fetch-first). To always do that, set `fetch = true` below [`[defaults.tidy]`](configuration.md#defaults-for-one-command) in your global configuration file.

To also notice branches that were deleted on the remote, run this before:

```sh
gitter fetch --prune
```
