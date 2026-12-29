[Usage guide](README.md)

# Filters

`-f` or `--filter` chooses the repositories. It works the same with `list`, with the commands that run something, with `tidy`, and with most of `meta`:

```sh
gitter ls -f 'dirty:'                       # with uncommitted changes
gitter -f 'branch:main' pull                # on the branch main
gitter exec -f 'name:service+' cargo test   # with a name that starts with service
```

To never see some repositories at all, [ignore them](#ignore-repositories) instead.

Always put a filter in single quotes. Otherwise the shell takes `|`, `&`, `!`, `<` and `>` for itself.

A filter is a word, a colon and a value. If you are not sure what it selects, try it with `gitter ls` first.

## By name and place

| Filter | Matches |
| --- | --- |
| `name:api` | The name of the directory of the repository |
| `path:services/` | The directory that contains it, relative to the workspace, with a `/` at the end. For one at the top of the workspace, it is empty. `path:./services/` works too |
| `label:backend` | A [label](metafile.md#labels) from the metafile. `label:` alone matches any label. Without a metafile, it is an error |
| `remote:+github.com+` | The fetch URL of any remote |
| `language:Rust` | The language with the most lines of code |
| `worktree:api` | The [linked worktrees](options.md#linked-worktrees) of the repository `api`, and `worktree:` all of them. They are only found with `--worktrees` |
| `bare:` | Bare repositories |

If an address has a [password](metafile.md#passwords), output leaves it out, but `remote:` compares with the whole address. So start with a `+`: `remote:+example.com/team/api.git`.

## By work that is not finished

| Filter | Matches |
| --- | --- |
| `dirty:` | Uncommitted changes, including new files |
| `unpushed:` | Commits that are on no remote |
| `ahead:` | Commits that the upstream does not have |
| `behind:` | Commits that are only in the upstream |
| `stash:` | Stashed work |
| `state:` | An operation in progress. `state:rebase` matches only that one |

`ahead:`, `behind:`, `unpushed:` and `stash:` can also have a number: `behind:3` for exactly 3, `behind:>5` for more, and `behind:<5` for fewer.

- `ahead:` and `behind:` never match a branch without an upstream.
- `unpushed:` counts the commits of all local branches, and of a detached `HEAD`. Unlike `ahead:`, it also finds a branch that was never pushed. In a repository without a remote, that is every commit. A mirror has no count and never matches.

## By branch, author and age

| Filter | Matches |
| --- | --- |
| `branch:main` | The current branch |
| `upstream:origin/main` | The upstream of the current branch. `upstream:` matches if there is one |
| `upstream:gone` | An upstream that was deleted, which often means that the branch was merged |
| `author:+ada+` | The name or email of the author of the latest commit |
| `active:<7d` | A latest commit that is newer than 7 days. `active:>1y3mo` matches older ones, and `active:2d` those of about that age, within one minute |

The units for `active:` are `y` (years), `mo` (months), `d` (days), `h` (hours), `mi` (minutes) and `s` (seconds). You can combine them.

`behind:`, `ahead:`, `unpushed:` and `upstream:` only know what was fetched last. Run `gitter fetch --prune` first, or use [`gitter ls --fetch`](listing.md#fetch-first).

## Match a part of a text

A text must match completely, unless it has a `+`:

| Pattern | Matches |
| --- | --- |
| `name:api` | Only `api` |
| `name:api+` | Starts with `api` |
| `name:+api` | Ends with `api` |
| `name:+api+` | Contains `api` |

Put quotes around a value with spaces or any of `( ) & | !`, and keep the `+` outside:

```sh
gitter ls -f 'author:"Ada Lovelace"'
gitter ls -f 'author:+"van R"+'
```

For `dirty:` and `bare:`, any text after the colon is ignored.

## Combine filters

| Write | Meaning |
| --- | --- |
| `&&` | Both must match |
| `\|\|` | At least one must match |
| `!` | Must not match |
| `( )` | Belongs together |

```sh
gitter ls -f 'dirty: || unpushed: || stash:'
gitter ls -f 'behind:>5 && !state:'
gitter ls -f 'path:services+ && (branch:main || branch:release+)'
gitter ls -f '!(name:test+ || name:temp+)'
```

A single `&` or `|` works too. An empty filter is an error, so that a variable without a value, as in `-f "$FILTER"`, does not select every repository.

## Ignore repositories

If `gitter` should never touch some repositories, name them in a file called `.gitterignore`. Put it in the workspace, or in any directory below it. It has the format of [`.gitignore`](https://git-scm.com/docs/gitignore):

```text
# Every directory called legacy, at any depth
legacy

# Only the one next to this file
/scratch

# Everything in archive
archive/

# Everything in vendor, except vendor/ours
vendor/*
!vendor/ours
```

To leave out some only once, use a filter instead.

### Patterns

| Pattern | What it ignores |
| --- | --- |
| `name` | Directories with this name, at any depth |
| `/name` or `./name` | Only the one next to the file. `./` is how `gitter` shows paths |
| `path/to/repo` | This path. A pattern with a `/` at the start or in the middle starts at the directory of the file |
| `*`, `?`, `[a-z]` | Any text, one character, or one of these characters, but never a `/` |
| `**` | Any number of directories: `libs/**/old`, `**/old`, `libs/**` |
| `!pattern` | Nothing: it brings back what a line above has ignored |
| `# text` | Nothing: it is a comment. For a name that starts with `#` or `!`, write `\#` or `\!` |

The last pattern that matches counts, and a file further down comes before those above it.

### Allow only some directories

If a directory is ignored, so is everything in it. `gitter` does not even look into it. That makes it faster, and there is no warning if the directory cannot be opened, but `!` cannot bring back a repository in it. So ignore the contents instead, as with `vendor/*` above:

```text
/*
!/apps
!/libs
```

### What is different from Git

- The patterns are only compared with directories, so `name` and `name/` are the same.
- `gitter` does not read `.gitignore`, your global ignore file, or a `.gitterignore` above the workspace.
- The file cannot ignore the directory it is in. If the workspace is a repository itself, leave it out with `--filter`.
- A pattern that is not valid is an error, so that no command runs where it should not.

`gitter help gitterignore` shows a summary.
