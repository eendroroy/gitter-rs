[Usage guide](README.md)

# Run commands

| You want to run | Write |
| --- | --- |
| [A Git command](#git-commands) | `gitter status --short` |
| [Another program](#other-programs) | `gitter exec cargo test` |
| [Shell code](#shell-code) | `gitter exec bash -c 'git status --short \| head -5'` |
| [A script file](#a-script-file) | `gitter script ./maintenance.sh` |

Three things are the same for all of them:

- **Try it first.** `--dry-run`, or `-n`, shows what would run without running it: `gitter -n pull`.
- **Choose the repositories** with a [filter](filters.md): `gitter -f 'branch:main' pull`.
- **Options of `gitter` come first.** All that follows the Git command, the program or the code belongs to it. See [where options go](commands.md#where-options-go).

[Placeholders](placeholders.md) such as `{_name_}` stand for details of each repository.

## Git commands

Leave out the word `git`, or write it, or its alias `g`: `gitter status --short` and `gitter git status --short` are the same.

**If Git and `gitter` have the same option**, put `--` before the Git arguments. This matters most for `-c` and `-C`, which are `--show-command` and the workspace for `gitter`, also after `gitter git`:

```sh
gitter -- -c color.ui=never log -1
gitter -- -C src status --short
```

**If you mistype a command of `gitter`**, such as `gitter lst`, nothing runs, and `gitter` suggests the right one. `gitter git lst` and `gitter -- lst` pass everything to Git in any case.

## Other programs

```sh
gitter exec cargo test
gitter e echo '{_name_} is in {_path:a_}'
```

`exec`, or `e`, starts the program itself, without a shell. For `*`, `|` or `$HOME`, use a shell.

## Shell code

Name the shell, its option for code, and the code in single quotes:

```sh
gitter exec bash -c 'git status --short | head -5'
gitter exec zsh -c 'print -l *(.)'
gitter exec pwsh -Command 'Get-ChildItem | Measure-Object'
```

- This works with every shell that is installed. For longer code, use a script file.
- [Placeholders](placeholders.md#placeholders-in-shell-code) in the code are safe in `sh`, `bash`, `dash`, `ksh`, `zsh`, `csh`, `tcsh`, `fish`, `elvish` and PowerShell. Do not use them in the code of other shells, such as `nu`: a name could run as code there.
- Your aliases are missing, as shells do not load them for `-c`. With `zsh -ic`, they work.
- `gitter bash '<CODE>'`, or `gitter b`, is the former way to write `gitter exec bash -c '<CODE>'`. It is deprecated: it still works, with a warning.

## A script file

```sh
gitter script ./maintenance.sh
gitter s ./release.sh -S bash -- 1.2.0 '{_name_}' --force
```

`script`, or `s`, runs the file in the directory of each repository.

| Option | Meaning |
| --- | --- |
| `-S`, `--shell <SHELL>` | `bash`, `elvish`, `fish`, `powershell` or `zsh`. Without it, the one in `$SHELL`, or else Bash |
| `-P`, `--placeholder` | Fill in placeholders in the file before it runs. Without it, the file runs as it is |
| `-- <ARGS>` | Arguments for the script, which can have placeholders in any case |

The script gets its arguments as plain text: in `$1`, `$2` and so on for Bash and Zsh, in `$argv` for Fish, and in `$args` for Elvish and PowerShell. With `--placeholder`, PowerShell takes them only by position, not by name (`-Name value`).

## Choose what is printed

For each repository, `gitter` prints its line, the command after `$`, and what the command prints.

| Option | What it does |
| --- | --- |
| `--plain` | Prints only what the commands print, for example to pass it on: `gitter --plain exec cat VERSION \| sort -u` |
| `-i never` | Leaves out the line about the repository |
| `-c never` | Leaves out the command |
| `-q` | Leaves out what the command prints to standard output, but not its errors |
| `--group` | Prints [each different result once](#compare-the-results) |
| `--hide-empty` | Leaves out repositories [without output](#hide-empty-results) |
| `--json` | Prints [the results as JSON](#get-the-results-as-json) |

`--plain` is short for `-i never -c never`. If you also give one of these, that one decides: `--plain -i always` hides only the commands. A dry run still shows the commands.

So `--plain` hides what `gitter` adds, `-q` what the commands print, and `--hide-empty` whole repositories.

You can copy the command after `$` into shells such as `sh`, `bash` and `zsh`. It shows the values of placeholders as plain text, even inside code for a shell. So check it first if a name may contain special characters.

### Hide empty results

A search often finds something in only a few repositories. `--hide-empty` leaves out the others:

```sh
gitter --hide-empty --ok-status 1 grep -n TODO
```

```text
./libs/api  main  f2e91f8e  4 d  Ada
$ git grep -n TODO
main.py:1:TODO: tidy up

39 repositories without output
```

- **Empty** means that the command succeeded, and printed nothing at all, neither to standard output nor to standard error. `git pull` is never empty, as it says `Already up to date.`
- **Failures** are always shown. If a status is only an answer, as here for `git grep`, accept it with [`--ok-status`](#a-status-can-be-an-answer).
- With `-q`, only errors and failures are left. With [`--group`](#compare-the-results), the group without output is left out.
- A dry run shows all repositories, as there is no output yet.
- As with `--jobs`, commands get no input, and their output appears once they have ended.
- `--plain` and `--json` cannot be used with it. It cannot be a default, but [saved commands](configuration.md#saved-commands) can have it.

## Run in several at once

```sh
gitter -j8 fetch
gitter exec -j4 cargo test
```

With `-j` or `--jobs`, commands run in several repositories at the same time. The results still come in the usual order, and are not mixed up. So a repository is shown when its command and those of all before it are done.

- **Progress:** if it takes longer than a second, a [progress bar](#progress) appears.
- **No input:** the commands cannot ask for anything, such as a password. Run those that do without `--jobs`.
- **No colors:** the commands do not write to the terminal directly, so most leave out colors and progress bars. To get the colors of Git: `gitter -j8 -- -c color.ui=always status`.
- **Not always faster:** programs that use the whole computer by themselves, such as builds, may take as long as before.

### Progress

After a second, the bottom of the terminal shows how much is done, and which result comes next. Results keep appearing above it:

```text
|███████▌           |  40%  16/40 done, waiting for ./libs/api
```

- Its color goes from red at 0% over yellow to green at 100%, gradually if the terminal has enough colors. [`--color never`](commands.md) and `NO_COLOR` turn that off.
- At the end, it disappears. It is never in a file, a pipe or `--json`, nor in a terminal that cannot take a line back (`TERM=dumb`).
- After output without a line break at its end, it waits for the next result, as it would erase the last line of that output.
- `--timeout`, [`--group`](#compare-the-results), [`--hide-empty`](#hide-empty-results) and [`--fetch`](listing.md#fetch-first) have it too. Without any of these options, commands use the terminal themselves, so there is none.
- Without UTF-8, in the console of Linux, or [if you turn Unicode off](configuration.md#without-unicode), it looks like `[#######------------]`. A narrow terminal shows only the percentage and the text.

## Set a time limit

```sh
gitter --timeout 30s fetch
```

```text
failed  ./libs/api  stopped after 30s
4 ok, 1 failed
```

A command that takes longer is stopped, together with the programs that it started, and the other repositories go on. The limit is for each repository, not for the whole run. The units are `s`, `mi`, `h`, `d`, `mo` and `y`, and can be combined: `1h30mi`.

On Linux and macOS, the programs are first asked to end, which lets Git remove its lock files, and are forced to after 2 seconds. On Windows, they are always forced to. As with `--jobs`, commands get no input, and their output appears once they have ended.

## If a command fails

The other repositories still run. At the end, `gitter` lists the failures, and exits with status 1:

```text
failed  ./libs/api  exit status 1
failed  ./tools/x   not started: No such file or directory
4 ok, 2 failed
```

To stop at the first failure instead, add `--fail-fast`. The total then says how many were skipped: `2 ok, 3 skipped, 1 failed`. With `--jobs`, commands that already run may finish, so there can be more than one failure.

### Run again where it failed

`--failed` selects the repositories in which the last command failed, or was skipped because of `--fail-fast`:

```sh
gitter -j8 pull
gitter ls --failed      # where did it fail?
gitter --failed pull    # try again, only there
```

- The last command is the last `git`, `exec` or `script` in the same workspace, whatever it ran. `gitter` says when that was. A dry run, `list` and `meta` do not count.
- If nothing failed, `--failed` is an error. It never runs everywhere instead.
- It works together with `--filter`. Repositories that the filter leaves out are still remembered.
- The paths are saved in `$XDG_STATE_HOME/gitter`, or else in `~/.local/state/gitter` on Linux and macOS and `%LOCALAPPDATA%\gitter` on Windows, never in the workspace.

## Stop gitter

Ctrl-C stops `gitter` and the commands that run. So does `kill` on Linux and macOS, also from a service manager or a CI job. The next repositories are not started.

On Linux and macOS, `gitter` waits until its commands and the programs that they started have ended, so that they can clean up. What does not end in time is forced to:

| Stopped by | Time to clean up |
| --- | --- |
| Ctrl-C | 10 seconds, and then 5 more after they are asked again. Press Ctrl-C again if you do not want to wait |
| `kill`, a closed terminal, or output that nobody reads any more, as with `\| head` | 5 seconds, or up to 10 for a closed terminal |

- A program that a command has left in the background on purpose, such as a server or an editor, goes on once that command has ended.
- In some sandboxes, `gitter` may not see which programs run. It then stops only the commands themselves, and says so: `cannot find out which programs run`.
- `kill -9` ends `gitter` at once, so its commands go on. On Windows, they also go on if `gitter` is ended from outside.

## Exit status

| Status | Meaning |
| --- | --- |
| `0` | Everything worked, or there was nothing to do. Also if no repository is found, or none matches the filter |
| `1` | A command failed or could not be started in at least one repository, `meta` found [a problem](metafile.md#what-the-rows-mean), or `gitter` could not do its work, for example because a script file does not exist |
| `2` | The options or arguments are wrong, including an invalid filter or sort order, or there is a mistake in a configuration file. Nothing was run |

### A status can be an answer

`git grep` ends with status 1 if it finds nothing, and `git diff --quiet` if there are changes. To not count that as failed, name the status:

```sh
gitter --ok-status 1 grep -n TODO
```

- 0 is always fine. For several others, use commas: `--ok-status 1,3`.
- Any other status still counts as failed, such as 128 for an error of Git. So this is safer than `|| true` in shell code.
- So does a command that is stopped, runs into the [time limit](#set-a-time-limit), or cannot be started.
- [`--json`](#get-the-results-as-json) still shows the real status.

### What goes where

Results go to standard output. Notes, totals, warnings and errors go to standard error, so you can pass on the results alone.

### Repositories that cannot be opened

`gitter` cannot open some repositories, for example if `.git/config` is damaged, or if they use an extension of Git that it does not know. It is the same if `gitter` crashes on one because of a mistake of its own. Please [report that](troubleshooting.md#something-else), with the lines before it:

```text
failed  ./tools/new  cannot be opened: unsupported extension name extensions.example
failed  ./odd        made gitter crash (please report it)
```

They never stop the others, not even with `--fail-fast`:

| Where | What happens | Status |
| --- | --- | --- |
| `git`, `exec`, `script`, `tidy` | They count as failed, also in a dry run | 1 |
| `list` | A warning | 0 |
| With `--filter` | A warning, and nothing runs in them, as the filter cannot be checked | Not changed |

### Directories that cannot be opened

If `gitter` cannot open a directory while it looks for repositories, or the `.git` of one, there is only a warning, and the exit status stays the same. To leave out such a directory, name it in [`.gitterignore`](filters.md#ignore-repositories). If it cannot open the workspace itself, it stops with status 1.

## Compare the results

With many repositories, you often want to know which ones differ. `--group` prints each different result once, below the repositories that gave it:

```sh
gitter --group exec cat VERSION
```

```text
3 repositories: ./apps/web, ./libs/api, ./libs/auth
1.4.0

1 repository: ./tools/cli
1.3.2

1 repository: ./tools/old  exit status 1
cat: VERSION: No such file or directory

4 ok, 1 failed
```

The largest group comes first. As the groups are only known at the end, nothing but the [progress](#progress) appears before that, and nothing at all if you stop `gitter`.

- **Results are the same** if the exit status, standard output and standard error are, down to the last space. So commands that print a time or their own path, such as `cargo test`, give a group for each repository.
- **To compare large files**, print a checksum: `gitter --group exec bash -c 'shasum < Cargo.lock'`.
- **If a setting may be missing**, accept the [status](#a-status-can-be-an-answer) for that: `gitter --group --ok-status 1 config --get pull.rebase`.
- **Failures** have their status next to the repositories, instead of in a list at the end. What `--fail-fast` skipped is only in the totals, and a repository that [cannot be opened](#repositories-that-cannot-be-opened) has a row above them.
- With `-q`, only the exit status and the errors are compared. A dry run looks as usual, as there are no results yet.
- As with `--jobs`, commands get no input. Without `-j`, they still run one after another.
- `--plain`, `--json`, `--show-info`, `--show-command` and `--info-template` cannot be used with it. It cannot be a default, but [saved commands](configuration.md#saved-commands) can have it.

## Get the results as JSON

With `--json`, you get one array instead of text, once all commands have ended:

```sh
gitter --json rev-parse HEAD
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

| Field | What it is |
| --- | --- |
| `path` | The path of the repository, as in [`list --json`](listing.md#as-json) |
| `command` | What ran. [Passwords](metafile.md#passwords) in addresses from placeholders are left out |
| `status` | The exit status, or `null` if there is none |
| `error` | Why there is no `status`: `not started: …`, `signal 9 (SIGKILL)`, or `skipped` after a failure with `--fail-fast`. Otherwise `null`, also in a dry run |
| `stdout`, `stderr` | What the command printed. `stdout` is `null` with `--quiet`. Bytes that are not UTF-8 are replaced by `\ufffd` |

A repository that [cannot be opened](#repositories-that-cannot-be-opened) has its entry at the end, with the reason in `error`, and `null` in everything else but `path`.

`gitter` still exits with status 1 if a command failed, and commands get no input. `--info-template`, `--align`, `--show-info` and `--show-command` cannot be used with it.

## Delete finished branches

`tidy` finds local branches that are merged and can go. It only shows them, unless you add `--delete`:

```sh
gitter fetch --prune    # notice what was merged or deleted on the remote
gitter tidy             # show them
gitter tidy --delete    # delete them
```

```text
delete  ./apps/web  fix/login    1d86c6ac52f0  merged into origin/main
keep    ./libs/api  feature/new  0a4c1be27d93  looks squash-merged into origin/main
keep    ./libs/api  feature/old  f2e91f8e0c5b  upstream is gone, 2 commits not merged
1 to delete, 2 to keep (dry run, nothing changed)
```

| Word | What it means | What you can do |
| --- | --- | --- |
| `delete` | All commits of the branch are in the default branch of its remote, such as `origin/main`. This also finds a branch that still exists on the remote, or that has no commits of its own yet | To get a deleted branch back, use the commit that is shown: `git branch fix/login 1d86c6ac52f0` |
| `keep`, `looks squash-merged` | The branch was deleted on the remote, and merging it would change nothing in the default branch | Select it with [`--squashed`](#squash-merges) |
| `keep`, `not merged` | The branch was deleted on the remote, but has work that the default branch does not have. It may exist nowhere else, so `tidy` never deletes these | Check them, and delete them with `git branch -D` |
| `skip` | Git does not know the default branch of the remote | Run `git remote set-head origin --auto` in that repository, which asks the remote |

`tidy` never touches the default branch, a branch that a working tree is on (also a [linked one](https://git-scm.com/docs/git-worktree)), repositories without a remote, or anything on the remote.

### Squash merges

A squash or rebase merge makes new commits, so those of the branch never get into the default branch. `tidy` compares the contents instead, and deletes such branches only with `--squashed`:

```sh
gitter tidy --squashed            # show them as well
gitter tidy --squashed --delete   # delete them
```

- **It is no proof.** Somebody can have made the same change separately, and earlier versions of the work are only in the branch. The commit that is shown brings it back.
- **Some are not recognized**, for example if the default branch has changed the same lines again since. They stay `not merged`.

### Fetch before tidy

`gitter tidy --fetch` [fetches first](listing.md#fetch-first), but unlike `gitter fetch --prune`, it does not notice branches that were deleted on the remote.
