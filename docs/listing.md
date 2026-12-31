[Usage guide](README.md)

# List repositories

```sh
gitter ls                       # one line for each repository
gitter ls -f 'dirty:'           # only those with uncommitted changes
gitter ls --sort time --reverse # the latest commit first
gitter ls -C ~/work -d 4        # in another directory, up to four levels down
```

The full name of the command is `list`. It has other ways to show the repositories, of which you can use one at a time:

| Option | What you get |
| --- | --- |
| [`--tree`](#as-a-tree) | The same lines, as a tree of directories |
| [`-l`, `--long`](#with-all-details) | All details, on several lines |
| [`--json`](#as-json) | All details, for other programs |

`--long` and `--json` read all files and the whole history, to count lines, commits and contributors. So they can be slower. `--info-template` and `--align` cannot be used with them.

## As a tree

```text
.
├─ scratch         main  8c5c2e75  2 h  Ada Lovelace
├─ apps
│  └─ web   dirty  main  1d86c6ac  3 d  Ada Lovelace
└─ libs
   └─ api          dev   f2e91f8e  4 d  Ada Lovelace
```

- The lines can also be [plain ASCII](configuration.md#without-unicode).
- The first line is the workspace, with its details if it is a repository itself.
- Each directory lists its repositories first and then its directories, both by name. With another `--sort`, they follow that order, and a directory comes where its first repository does.
- The tree takes the place of `{_repo_}` in `--info-template`, and is always the first column.

## With all details

```text
./libs/api
  path      /home/ada/work/libs/api
  branch    dev
  default   main
  upstream  origin/dev  2 ahead, 0 behind
  status    3 uncommitted changes
  commit    f2e91f8e  Read the port from the settings
  author    Ada Lovelace <ada@example.com>
  date      2026-12-24 09:30:12  4 d ago
  release   v1.4.0  12 commits since
  remote    origin  git@example.com:libs/api.git
  web       https://example.com/libs/api
  fetched   2 h ago
  counts    182 commits, 4 contributors, 5 branches, 12 tags, 1 stash, 0 linked worktrees
  code      5120 lines  Rust 4800, TOML 200, Shell 120
  size      4.2M
  user      Ada Lovelace <ada@example.com>
```

`-` stands for a value that the repository does not have. Some lines need an explanation:

| Line | What it is |
| --- | --- |
| `default` | The [default branch](placeholders.md#the-default-branch) of the remote |
| `status` | The number of files with uncommitted changes. Also names an operation in progress, such as a merge, and says if the repository is bare or a shallow clone |
| `release` | The [latest tag](placeholders.md#tags-and-releases) in the history of the branch |
| `remote` | One line for each remote, with its push URL if that is another one. [Passwords](metafile.md#passwords) are left out |
| `web` | The [web page](placeholders.md#the-web-page) that probably belongs to the first remote, if it is on a server |
| `fetched` | The last `git fetch` or `git pull`, if [that is known](filters.md#when-was-the-last-fetch) |
| `counts` | Contributors are the authors of the commits in the current branch, told apart by email. A `.mailmap` file joins the addresses of one person |
| `code` | The lines of code per language in the working tree, without empty lines, comments and ignored files |
| `size` | What Git stores, without the files in the working tree |
| `user` | The name and email that Git would use for a new commit |

## As JSON

`--json` prints an array with an object for each repository, or `[]` if there are none. A value that is missing is `null`.

| Fields | What they are |
| --- | --- |
| `name`, `path`, `absolute_path`, `nesting` | `path` is relative to the workspace, without the `./` of the other output. `.` is the workspace itself |
| `branch`, `detached` | `branch` is `null` if `HEAD` is detached (`detached` is `true`), or if there are no commits (`false`) |
| `default_branch`, `upstream`, `upstream_gone`, `ahead`, `behind`, `unpushed` | As in the [placeholders](placeholders.md#branch-and-upstream) |
| `fetched_at` | The last fetch in seconds since 1970, or `null` if it is [not known](filters.md#when-was-the-last-fetch) |
| `dirty`, `changes`, `state`, `bare`, `shallow` | `changes` is the number of files with uncommitted changes. `state` is an operation in progress, such as `merge` |
| `commit` | The latest one: `hash`, `summary`, `author_name`, `author_email`, `time` in the local time zone, and `timestamp` in seconds since 1970 |
| `tag` | The one on the current commit |
| `release`, `unreleased` | The [latest tag](placeholders.md#tags-and-releases) in the history, and the number of commits after it |
| `remotes`, `remote` | All remotes, and only the first by name. Each has `name`, `fetch_url` and `push_url`, without [passwords](metafile.md#passwords). `remote` also has `web_url`, its probable [web page](placeholders.md#the-web-page) |
| `languages`, `language`, `lines_of_code` | Every language with its `name` and `lines_of_code`, the name of the first, and the total |
| `size`, `size_bytes` | A text for people, and a number |
| `labels` | From the [metafile](metafile.md#labels) |
| `user_name`, `user_email` | What Git would use for a new commit |
| `worktree_of` | The path of the main repository, for a [linked worktree](#linked-worktrees) |
| `commit_count`, `contributor_count`, `branch_count`, `tag_count`, `stash_count`, `remote_count`, `worktree_count` | Numbers |

## Sort

```sh
gitter ls --sort time --reverse   # the latest commit first
gitter ls -s size -t '{_repo_}  {_size_}'
gitter ls -s '{_language_}{_commit:c_}'
```

`--sort` works with all commands that look for repositories. It takes one of these names, or a template with [placeholders](placeholders.md):

| Name | Order |
| --- | --- |
| `path` | The workspace itself, then the least nested, then by path and name |
| `name`, `branch`, `author`, `language` | By text |
| `remote` | By the fetch URL, with a password if it has one |
| `time` | Oldest latest commit first |
| `fetched` | Latest fetch first, unlike `time` |
| `size`, `commits`, `changes`, `ahead`, `behind`, `unpushed`, `unreleased`, `stash` | Smallest first |

- A template is compared one placeholder after the other: numbers, sizes and times by their value, everything else as text. Any other text in it makes no difference.
- The ages `{_time:r_}`, `{_time:rc_}` and `{_fetched:r_}` put the latest one first, unlike `time` and `{_time:a_}`.
- Repositories without a value come first, and those with equal values are sorted by path. `--reverse` turns all of this around.

## Change the line

`-t` sets the line about each repository, here and for commands that run something:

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

## Fetch first

`gitter ls` never uses the network, so `behind:` only knows what was fetched last. `--fetch` runs `git fetch` first. [`tidy`](running.md#delete-finished-branches) and [`meta status`](metafile.md#compare-status) have it too:

```sh
gitter ls --fetch -f 'behind:'
gitter -j4 --timeout 30s ls --fetch   # in 4 at once instead of 8, with a time limit
```

- **If it fails** in a repository, there is a warning, and the repository is listed as it is. Git cannot ask for a password there. Repositories without a remote are left out.
- **With `--failed`**, it fetches only [where the last command failed](running.md#run-again-where-it-failed).
- **With a filter**, it fetches only in the repositories that match, if fetching cannot change that: with `name:`, `path:`, `branch:`, `remote:`, `label:`, `dirty:`, `changes:`, `language:`, `has:`, `user:`, `worktree:` and `bare:`. With any other, such as `behind:`, it fetches everywhere, and then checks the filter.
- **To always fetch**, set `fetch = true` as [a default](configuration.md#defaults-for-one-command) in your global configuration file.

## Linked worktrees

`git worktree add` creates another working directory for a repository. `gitter` leaves these out, unless you add `--worktrees`:

```sh
gitter ls --worktrees
gitter --worktrees -f 'worktree:api' status --short
```

```text
./api         main   1d86c6ac  2 h  Ada Lovelace  -
./api-login   login  f2e91f8e  5 d  Ada Lovelace  api
```

- The last column names the main repository. It is only there if a linked worktree is listed, and you did not set another `--info-template`. The placeholder for it is `{_worktree_}`.
- A linked worktree is only found in the workspace and up to `--max-depth`. Its main repository can be somewhere else.
- A repository and its worktrees share their branches and what was fetched. So `gitter --worktrees fetch` does the same work several times, and with `--jobs`, two of them can get in each other's way. `gitter ls --worktrees --fetch` fetches only once for each repository.
- `meta` and `tidy` never look at linked worktrees.
