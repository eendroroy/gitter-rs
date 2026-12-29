[Usage guide](README.md)

# All options

These options work with more than one command. Those of a single command are on its page, and in its help: `gitter help tidy`.

## Which repositories

| Option | What it does | Default |
| --- | --- | --- |
| `-C`, `--pwd <DIRECTORY>` | Use this directory as the workspace | The current one |
| `-d`, `--max-depth <N>` | How deep to look: `1` finds repositories directly in the workspace, `2` also those one directory further down, and so on. Repositories inside others are found too | `2` |
| `-f`, `--filter <EXPRESSION>` | Only those that match a [filter](filters.md) | All |
| `--failed` | Only those in which [the last command failed](running.md#run-again-where-it-failed) or was skipped | |
| `--worktrees` | Also [linked worktrees](#linked-worktrees) | |

## How they are shown

| Option | What it does | Default |
| --- | --- | --- |
| `-s`, `--sort <ORDER>` | [Sort](#sort) by a detail, such as `time` or `size`, or by a template | `path` |
| `-r`, `--reverse` | Turn the order around | |
| `-t`, `--info-template <TEMPLATE>` | [Change the line](#change-the-line) about each repository | `{_repo_}  {_dirty_}  {_branch:n_}  {_hash:8_}  {_time:r_}  {_author:n_}` |
| `-a`, `--align <WHEN>` | Align the columns: `always` or `never` | `always` |
| `--color <WHEN>` | Colors in what `gitter` itself prints, also in help and errors: `auto`, `always` or `never` | `auto` |

`--color auto` looks at standard output and standard error separately, and colors each only if it goes to a terminal. It follows `NO_COLOR` and `CLICOLOR_FORCE`. Commands that `gitter` runs decide on their own colors.

## How commands run

For `git`, `exec`, `bash` and `script`. Some work with other commands too:

| Option | What it does | Also for |
| --- | --- | --- |
| `-n`, `--dry-run` | [Show what would happen](running.md), without doing it | `meta` with `init`, `add`, `remove`, `label`, `unlabel`, `dump` and `sync`, `run --init`, `man --write`. Before `tidy`, it also stops `--delete` |
| `-j`, `--jobs <N>` | Run in [`N` repositories at once](running.md#run-in-several-at-once). `1` without it | `meta sync`, which clones 4 at once without it, and `--fetch`, which fetches in 8 |
| `--timeout <TIME>` | [Stop a command](running.md#set-a-time-limit) that takes longer, such as `30s` or `5mi` | `--fetch` |
| `--fail-fast` | Skip the rest [after a failure](running.md#if-a-command-fails) | |
| `--plain` | [Print only](running.md#choose-what-is-printed) what the commands print | |
| `--json` | Print the [results as JSON](running.md#get-the-results-as-json) | `list`, `meta status` and `meta list` |
| `-i`, `--show-info <WHEN>` | Show the line about each repository: `always` or `never` | |
| `-c`, `--show-command <WHEN>` | Show the command: `always` or `never` | |
| `-q`, `--quiet` | Hide what the commands print to standard output | |

## Configuration

| Option | What it does |
| --- | --- |
| `--no-defaults` | Ignore the [defaults](configuration.md#without-defaults) from the configuration files, for example in scripts |

`--fetch` belongs to `list`, `tidy` and `meta status`, and so goes after them. See [fetch first](listing.md#fetch-first).

## Where options go

Most options can go before or after the name of the command: `gitter -d 3 ls` and `gitter ls -d 3` are the same. A value can follow its short option directly: `-d3`.

But what follows a Git command or a program belongs to it. So write these before the Git command, or right after `git`, `exec`, `bash` or `script`:

```sh
gitter --dry-run pull
gitter exec --dry-run cargo test
gitter -j4 fetch     # gitter: four repositories at once
gitter fetch -j4     # Git gets -j4
```

- With `meta`, `--dry-run` can go anywhere: `gitter -n meta sync`, `gitter meta -n sync` and `gitter meta sync -n` are the same. `--jobs` goes before `meta` or after `sync`.
- `-j` and `--timeout` for `--fetch` go before the command: `gitter -j4 ls --fetch`.
- If a value is also the name of a command, write it with `=` before the command: `gitter --pwd=script list` for a directory called `script`. After the command, `gitter list -C script` works too.

**An option that a command does not use is an error**, such as `--filter` for `meta remove`. The help of the command lists those that it uses: `gitter help meta remove`. Only `--pwd`, `--color` and `--no-defaults` are accepted everywhere.

If you always want another value, [set a default](configuration.md#defaults).

## Sort

```sh
gitter ls --sort time --reverse   # the latest commit first
gitter ls -s size -t '{_repo_}  {_size_}'
gitter ls -s '{_language_}{_commit:c_}'
```

`--sort` takes one of these names, or a template with [placeholders](placeholders.md):

| Name | Order | Same as the template |
| --- | --- | --- |
| `path` | The workspace first if it is a repository itself, then the least nested, then by path and name | `{_nesting_}{_path:r_}{_name_}` |
| `name` | By text | `{_name_}` |
| `branch` | By text | `{_branch:n_}` |
| `author` | By text | `{_author:n_}` |
| `language` | By text | `{_language_}` |
| `remote` | By the fetch URL, with a password if it has one | `{_remote:f_}` |
| `time` | Oldest latest commit first | `{_time:a_}` |
| `size` | Smallest first | `{_size_}` |
| `commits` | Lowest number first | `{_commit:c_}` |
| `ahead` | Lowest number first | `{_ahead_}` |
| `behind` | Lowest number first | `{_behind_}` |
| `unpushed` | Lowest number first | `{_unpushed_}` |
| `stash` | Lowest number first | `{_stash:c_}` |

- A template is compared one placeholder after the other: numbers, sizes and times by their value, everything else as text. Any other text in it makes no difference.
- The ages `{_time:r_}` and `{_time:rc_}` put the latest commit first.
- Repositories without a value come first, and those with equal values are sorted by path. `--reverse` turns all of this around.

## Change the line

`-t` sets the line about each repository, with [placeholders](placeholders.md):

```sh
gitter ls -t '{_repo_}  {_branch:n_}  {_size_}'
```

Spaces separate the columns. For a space that belongs to a column, write `\s`:

```sh
gitter ls -t '{_name_}\son\s{_branch:n_}  {_dirty_}'
```

```text
scratch on main
api     on dev   dirty
```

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

- The last column names the main repository. It is only there if at least one linked worktree is listed, and you did not set another `--info-template`. The placeholder for it is `{_worktree_}`.
- Like any repository, a linked worktree is only found in the workspace and up to `--max-depth`. Its main repository can be somewhere else.
- A repository and its worktrees share their branches and what was fetched. So `gitter --worktrees fetch` does the same work several times, and with `--jobs`, two of them can get in each other's way. `gitter ls --worktrees --fetch` fetches only once for each repository.
- `meta` and `tidy` never look at linked worktrees.
