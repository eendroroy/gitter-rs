[Usage guide](README.md)

# List repositories

```sh
gitter ls                       # one line for each repository
gitter ls -f 'dirty:'           # only those with uncommitted changes
gitter ls --sort time --reverse # the latest commit first
gitter ls -C ~/work -d 4        # in another directory, up to four levels down
```

The full name of the command is `list`. `ls` and `l` are short for it.

There are four ways to show them:

| Option | What you get |
| --- | --- |
| none | One line for each. [Change the line](options.md#change-the-line) with `-t` |
| `--tree` | The same, as a tree of directories |
| `-l`, `--long` | All details, on several lines |
| `--json` | All details, for other programs |

`--tree`, `--long` and `--json` cannot be used together.

## As a tree

```sh
gitter ls --tree
```

```text
.
├─ scratch         main  8c5c2e75  2 h  Ada Lovelace
├─ apps
│  └─ web   dirty  main  1d86c6ac  3 d  Ada Lovelace
└─ libs
   └─ api          dev   f2e91f8e  4 d  Ada Lovelace
```

- The first line is the workspace, with its details if it is a repository itself.
- Directories without a repository are left out.
- Each directory lists its repositories first and then its directories, both by name. With another `--sort`, they follow that order, and a directory comes where its first repository does.
- The tree takes the place of `{_repo_}` in `--info-template`, and is always the first column.

## With all details

```sh
gitter ls --long
```

```text
./libs/api
  path      /home/ada/work/libs/api
  branch    dev
  upstream  origin/dev  2 ahead, 0 behind
  status    uncommitted changes
  commit    f2e91f8e  Read the port from the settings
  author    Ada Lovelace <ada@example.com>
  date      2026-12-24 09:30:12  4 d ago
  remote    origin  git@example.com:libs/api.git
  counts    182 commits, 4 contributors, 5 branches, 12 tags, 1 stash, 0 linked worktrees
  code      5120 lines  Rust 4800, TOML 200, Shell 120
  size      4.2M
  user      Ada Lovelace <ada@example.com>
```

| Line | What it is |
| --- | --- |
| `commit`, `author`, `date` | The latest commit |
| `user` | The name and email that Git would use for a new commit |
| `status` | Also names an operation in progress, such as a merge, and says if the repository is bare or a shallow clone |
| `remote` | One line for each remote, with its push URL if that is another one. [Passwords](metafile.md#passwords) are left out |
| `counts` | Contributors are the authors of the commits in the current branch, told apart by email. A `.mailmap` file joins the addresses of one person |
| `code` | The lines of code per language in the working tree, without empty lines, comments and ignored files |

`-` stands for a value that the repository does not have. `--info-template` and `--align` cannot be used with it.

## As JSON

```sh
gitter ls --json
```

This prints an array with every detail of each repository. A value that is missing is `null`.

| Field | Good to know |
| --- | --- |
| `path` | Relative to the workspace, without the `./` of the other output. `.` is the workspace itself |
| `branch` | `null` if `HEAD` is detached (`detached` is `true`), or if there are no commits (`detached` is `false`) |
| `remotes`, `remote` | All remotes, and only the first by name. [Passwords](metafile.md#passwords) are left out |
| `commit.time`, `commit.timestamp` | In the local time zone, and in seconds since 1970 |
| `size`, `size_bytes` | A text for people, and a number |
| `languages`, `language` | Every language with its lines of code, and only the first |
| `worktree_of` | The path of the main repository, for a [linked worktree](options.md#linked-worktrees) |

`--info-template` and `--align` cannot be used with it. If there are no repositories, it prints `[]`.

`--json` and `--long` read all files and the whole history to count lines, commits and contributors, so they can be slower than a plain list.

## Fetch first

`gitter ls` never uses the network, so `behind:` only knows what was fetched last. `--fetch` runs `git fetch` first:

```sh
gitter ls --fetch -f 'behind:'
```

```text
Fetching in 12 repositories ...
./libs/api  dev   f2e91f8e  4 d  Ada Lovelace
```

The first line says that this can take a moment. It goes to standard error, and `--json` leaves it out. [`tidy`](running.md#delete-finished-branches) and [`meta status`](metafile.md#compare-status) have `--fetch` too.

- **How many at once:** 8, or as many as `-j` says before the command: `gitter -j4 ls --fetch`. A [time limit](running.md#set-a-time-limit) works too: `gitter --timeout 30s ls --fetch`.
- **If it fails** in a repository, there is a warning, and the repository is listed as it is. Git cannot ask for a password there. Repositories without a remote are left out.
- **With `--failed`**, it fetches only [where the last command failed](running.md#run-again-where-it-failed).
- **With a filter**, it fetches only in the repositories that match, if the filter uses nothing but `name:`, `path:`, `branch:`, `remote:`, `label:`, `dirty:`, `language:`, `worktree:` or `bare:`. Fetching can change what the others compare, such as `behind:` or `active:`. With one of these, it fetches everywhere, and then checks the filter.
- **To always fetch**, set `fetch = true` as [a default](configuration.md#defaults-for-one-command) in your global configuration file.
