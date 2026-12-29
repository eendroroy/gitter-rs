[Usage guide](README.md)

# Common options

These options can be used with repository commands and may appear before or after the command name. A value can follow its short option directly: `-d3` is the same as `-d 3`.

A command stops with an error if you give it an option that it does not use, such as `--filter` for `meta remove`. The help of each command lists the options that it uses: `gitter help meta remove`. `list --json` and `list --long` do not use `--info-template` and `--align`. `--pwd` and `--color` are accepted everywhere.

| Option | Explanation |
| --- | --- |
| `-C`, `--pwd <DIRECTORY>` | Search this workspace directory instead of the current directory. |
| `-d`, `--max-depth <N>` | How deep to look for repositories: `1` finds those directly in the workspace, `2` also those one directory further down, and so on. Defaults to `2`. Repositories inside other repositories are found too. |
| `-f`, `--filter <EXPRESSION>` | Include only repositories matching a filter expression. |
| `--failed` | Include only repositories in which the last command failed or was skipped. See [run again where it failed](#run-again-where-it-failed). |
| `--worktrees` | Include linked worktrees. See [linked worktrees](#linked-worktrees). |
| `-t`, `--info-template <TEMPLATE>` | Set the repository information line. Supports placeholders. Defaults to `{_repo_}  {_dirty_}  {_branch:n_}  {_hash:8_}  {_time:r_}  {_author:n_}`. |
| `-s`, `--sort <ORDER>` | Sort by a detail, such as `time` or `size`, or by a template. Defaults to `path`: the workspace itself, then the least nested, then by path and name. See [sorting and templates](#sorting-and-templates). |
| `-r`, `--reverse` | Reverse the selected sort order. |
| `-a`, `--align <WHEN>` | Align output columns: `always` or `never`. Defaults to `always`. |
| `-c`, `--show-command <WHEN>` | Show or hide the executed command: `always` or `never`. Defaults to `always`. |
| `-i`, `--show-info <WHEN>` | Show or hide each repository's information line: `always` or `never`. Defaults to `always`. |
| `-q`, `--quiet` | Hide the child command's standard output. |
| `--color <WHEN>` | Color `gitter`'s own output, including help and errors: `auto`, `always` or `never`. Defaults to `auto`, which colors standard output and standard error separately, each only if it goes to a terminal, and follows `NO_COLOR` and `CLICOLOR_FORCE`. Commands that `gitter` runs decide on their own colors. |
| `--no-defaults` | Ignore the [defaults](configuration.md#without-defaults) from the configuration files, for example in scripts. |
| `-j`, `--jobs <N>` | For `git`, `exec`, `bash` and `script`: run in `N` repositories at once. Defaults to `1`. For `meta sync`: clone `N` at once. For `list`, `tidy` and `meta status` with `--fetch`: fetch `N` at once, by default 8. See [several at once](#several-at-once). |
| `--fail-fast` | For `git`, `exec`, `bash` and `script`: skip the remaining repositories after a failure. See [exit status](#exit-status). |
| `--timeout <TIME>` | For `git`, `exec`, `bash` and `script`, and with `--fetch`: stop a command that takes longer, such as `30s` or `5mi`. See [time limit](#time-limit). |
| `--plain` | For `git`, `exec`, `bash` and `script`: print only what the commands print, without the repository and command lines. |
| `--json` | For `git`, `exec`, `bash` and `script`: print the [results as JSON](commands.md#get-the-results-as-json). Before `list` and `meta`, the same as after them. |
| `-n`, `--dry-run` | For `git`, `exec`, `bash` and `script`: print each repository and command without running it. For `meta init`, `add`, `remove`, `dump` and `sync`: show what would change, without changing it. |

Put `--dry-run`, `--jobs`, `--fail-fast`, `--timeout`, `--plain` and `--json` before the command or Git arguments (`gitter --dry-run pull`) or right after the subcommand (`gitter exec --dry-run cargo test`). Anything after the Git arguments or program name is passed through to it: `gitter -j4 fetch` fetches in four repositories at once, while `gitter fetch -j4` gives `-j4` to Git. For `meta`, `--dry-run` can go before `meta`, after it, or after its subcommand: `gitter --dry-run meta sync`, `gitter meta --dry-run sync` and `gitter meta sync --dry-run` are the same. `--jobs` can go before `meta` or after `sync`.

Before the command, write a value that is also the name of a command with `=`: `gitter --pwd=script list` for a directory called `script`. After the command, `gitter list -C script` works too.

## Defaults

To use other defaults for `max-depth`, `sort`, `info-template` or `align`, change them in the [configuration file](configuration.md#defaults). `gitter run --init` creates it with the usual values, as in [this sample](../assets/config/global.toml). For example:

```toml
[defaults]
max-depth = 4
sort = "name"
```

A command can also have [defaults of its own](configuration.md#defaults-for-one-command), such as `tree = true` below `[defaults.list]`. `--no-defaults` ignores all of them.

An option on the command line [comes first](configuration.md#which-value-counts).

## Sorting and templates

```sh
gitter ls --sort time --reverse   # the latest commit first
gitter ls -s size -t '{_repo_}  {_size_}'
gitter ls -s '{_language_}{_commit:c_}'
```

`--sort` takes one of these names, or a template:

| Name | Order | Same as the template |
| --- | --- | --- |
| `path` | The workspace first if it is a repository itself, then the least nested, then by path and name | `{_nesting_}{_path:r_}{_name_}` |
| `name`, `branch`, `author`, `language`, `remote` | By text; `remote` is the fetch URL, with a password if it has one | `{_name_}`, `{_branch:n_}`, `{_author:n_}`, `{_language_}`, `{_remote:f_}` |
| `time` | Oldest latest commit first | `{_time:a_}` |
| `size` | Smallest first | `{_size_}` |
| `commits`, `ahead`, `behind`, `unpushed`, `stash` | Lowest number first | `{_commit:c_}`, `{_ahead_}`, `{_behind_}`, `{_unpushed_}`, `{_stash:c_}` |

A template is compared one placeholder after the other: numbers, sizes and times by their value, everything else as text. Any other text in it makes no difference. The ages `{_time:r_}` and `{_time:rc_}` put the latest commit first. Repositories without a value come first, and those with equal values are sorted by path. `--reverse` turns all of this around.

In `--info-template`, spaces separate the columns. For a space that belongs to a column, write `\s`:

```sh
gitter ls -t '{_name_}\son\s{_branch:n_}  {_dirty_}'
```

```text
scratch on main
api     on dev   dirty
```

## Several at once

```sh
gitter -j8 fetch
gitter exec -j4 cargo test
```

With `--jobs`, commands run in several repositories at the same time. The results are printed in the usual order, and the output of each repository stays in one piece. So a repository is shown when its command and those of all repositories before it are done.

- Commands do not write to the terminal directly, so most of them leave out colors and progress bars. To get Git's colors, use for example `gitter -j8 -- -c color.ui=always status`.
- Commands get no input. Without `--jobs`, run those that may ask for something, such as a password.
- Programs that use the whole computer by themselves, such as builds, may not get faster.

## Stop `gitter`

Ctrl-C stops `gitter` and the commands that run. So does `kill` on Linux and macOS, also from a service manager or a CI job: `gitter` passes it on to its commands. They then clean up by themselves, as Git does with its lock files. The next repositories are not started.

- Programs that a command has started itself may go on after `kill`, if the command does not stop them. With [`--timeout`](#time-limit), they get the signal too.
- `kill -INT` reaches only `gitter`, unless there is a `--timeout`. Use `kill` without an option.
- `kill -9` cannot be passed on. On Windows, nothing is passed on if `gitter` is ended from outside.

## Exit status

| Status | Meaning |
| --- | --- |
| `0` | Everything worked, or there was nothing to do |
| `1` | A command failed in a repository, `meta` found a problem, or `gitter` could not do its work, for example because a script file does not exist |
| `2` | The options or arguments are wrong, including an invalid filter or sort order, or there is a mistake in a configuration file. Nothing was run |

`git`, `exec`, `bash` and `script` run in every selected repository even if some fail. The failures are then listed on standard error with a total, and `gitter` exits with status 1 if the command failed or could not be started in any repository. This includes commands that use a non-zero status as an answer, such as `git diff --quiet` or `grep` without a match. A dry run does not run the command, so it reports no command failures, only how many repositories there are.

```text
failed  ./libs/api  exit status 1
failed  ./tools/x   not started: No such file or directory
4 ok, 2 failed
```

`gitter` cannot open some repositories, for example if `.git/config` is damaged, or if they use an extension of Git that it does not know. These count as failed, also in a dry run, and the reason is in the list:

```text
failed  ./tools/new  cannot be opened: unsupported extension name extensions.example
```

It is the same for a repository that `gitter` crashes on, because of a mistake in `gitter`. The lines before say where, so please [report it](troubleshooting.md#something-else) with them:

```text
failed  ./odd  made gitter crash (please report it)
```

Such repositories do not stop the others, not even with `--fail-fast`. `list` only warns about them and exits with status 0. A filter cannot be checked for them, so with `--filter`, nothing runs there, and `gitter` warns about them without counting them as failed.

If `gitter` cannot open a directory while it looks for repositories, it only warns, and the exit status stays the same, as nobody knows what is in there. To leave out such a directory, name it in [`.gitterignore`](ignoring-repositories.md):

```text
warning: ./private cannot be opened: Permission denied
  tip: to leave out such directories, name them in .gitterignore
```

If it cannot open the workspace itself, it stops with status 1.

With `--fail-fast`, no further repositories are started after the first failure, and the total says how many were skipped: `2 ok, 3 skipped, 1 failed`. With `--jobs`, commands that are already running may finish, so there can be more than one failure.

If no repository is found, or none matches the filter, `gitter` says so on standard error and exits with status 0. `list --json` prints `[]` instead.

An empty line separates the repositories, except in a dry run and with `-q`. With `--plain`, standard output holds only what the commands print: `gitter --plain exec cat VERSION | sort -u`. It is short for `--show-info never --show-command never`. If you also give one of these options, that option decides: `--plain --show-info always` hides only the commands. A dry run still shows the commands.

The command after `$` is quoted for POSIX shells such as `sh`, `bash` and `zsh`, so you can copy it. It shows the values of placeholders as plain text, even inside code for a shell, so check it before you paste it if a name may contain special characters.

`-q` does not hide standard error or the command and repository information lines; use `--show-command never` and/or `--show-info never` to hide those separately.

## Linked worktrees

`git worktree add` creates another working directory for a repository. `gitter` leaves these out, unless you add `--worktrees`:

```sh
gitter ls --worktrees
gitter ls --worktrees -f 'dirty: || state:'
gitter --worktrees -f 'worktree:api' status --short
```

```text
./api         main   1d86c6ac  2 h  Ada Lovelace  -
./api-login   login  f2e91f8e  5 d  Ada Lovelace  api
```

The last column names the main repository. It is only there if at least one linked worktree is listed, and you did not set another `--info-template`. The placeholder for it is `{_worktree_}`. `list --json` has the path of the main repository in `worktree_of`, which is `null` for others.

Like any repository, a linked worktree is only found in the workspace directory and up to `--max-depth`. Its main repository can be somewhere else.

A repository and its worktrees share their branches and what was fetched. So commands such as `gitter --worktrees fetch` do the same work several times, and with `--jobs`, two of them can get in each other's way. `gitter ls --worktrees --fetch` fetches only once for each repository. `meta` and `tidy` never look at linked worktrees.

## Run again where it failed

After a failure, `--failed` selects the repositories in which the command failed, or was skipped because of `--fail-fast`:

```sh
gitter -j8 pull
gitter ls --failed
gitter --failed pull
```

It is about the last run of `git`, `exec`, `bash` or `script` in the same workspace directory, whatever the command was. `gitter` says when that was. A run without failures leaves nothing to repeat, and `gitter --failed` is then an error, instead of running everywhere. A dry run, `list` and `meta` do not count as a run, so use `gitter ls --failed` to look at the repositories first. With `--fetch`, `list` and `tidy` then fetch only in these.

`--failed` works together with `--filter`. Repositories that the filter leaves out then are still remembered. The paths are saved in `$XDG_STATE_HOME/gitter`, or else in `~/.local/state/gitter` on Linux and macOS and `%LOCALAPPDATA%\gitter` on Windows, never in the workspace.

## Time limit

With `--timeout`, a command that takes too long is stopped, and the other repositories go on. There is no limit without it.

```sh
gitter --timeout 30s fetch
gitter --timeout 5mi -j4 exec cargo test
```

```text
failed  ./libs/api  stopped after 30s
4 ok, 1 failed
```

The units are `s`, `mi`, `h`, `d`, `mo` and `y`, as in the filter `active:`, and can be combined: `1h30mi`. The limit is for each repository, not for the whole run. The programs that the command started are stopped too. On Linux and macOS, they are first asked to end, which lets Git remove its lock files, and are forced to after 2 seconds. On Windows, they are always forced to.

As with `--jobs`, commands get no input, and their output appears once they have ended.
