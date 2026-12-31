[Usage guide](README.md)

# Filters

`-f` or `--filter` chooses the repositories. It works the same with `list`, with the commands that run something, with `tidy`, and with most of `meta`:

```sh
gitter ls -f 'dirty:'                       # with uncommitted changes
gitter -f 'branch:main' pull                # on the branch main
gitter exec -f 'name:service+' cargo test   # with a name that starts with service
```

Always put a filter in single quotes. Otherwise the shell takes `|`, `&`, `!`, `<` and `>` for itself. If you are not sure what a filter selects, try it with `gitter ls` first.

## Which one do I need?

Some filters are easy to confuse:

| Filters | The difference |
| --- | --- |
| [`name:`, `path:`, `has:`](#by-name-and-place) | The directory of the repository, the directory that contains it, or a file or directory in it. For `libs/api/Cargo.toml`, these are `name:api`, `path:libs/` and `has:Cargo.toml` |
| [`ahead:`, `unpushed:`](#by-work-that-is-not-finished), [`unreleased:`](#by-tag-and-release) | Commits of the current branch that its upstream does not have, commits of any local branch that are on no remote, or commits after the latest tag |
| [`dirty:`, `changes:`, `stash:`](#by-work-that-is-not-finished) | There is something uncommitted, how many files that is, or work that was put aside |
| [`tag:`, `tags:`, `release:`](#by-tag-and-release) | A tag on the current commit, any tag at all, or the latest one in the history |
| `active:`, [`fetched:`](#when-was-the-last-fetch), `behind:` | The age of the latest commit, the age of the last fetch, or how many commits were missing then |
| [`author:`, `user:`](#by-branch-author-and-age) | Who made the latest commit, or as whom you would commit |
| [`branch:`, `branches:`, `default:`](#by-branch-author-and-age) | The current branch has a certain name, a local branch with that name exists, or the current branch is the default one of the remote, whatever that is called |

## By name and place

| Filter | Matches |
| --- | --- |
| `name:api` | The name of the directory of the repository |
| `path:services/` | The directory that contains it, relative to the workspace, with a `/` at the end. For one at the top of the workspace, it is empty. `path:./services/` works too |
| `label:backend` | A [label](metafile.md#labels) from the metafile. `label:` alone matches any label. Without a metafile, it is an error |
| `remote:+github.com+` | The fetch URL of any remote. It is compared with a [password](metafile.md#passwords) that is in it, so start with a `+`: `remote:+example.com/team/api.git` |
| `language:Rust` | The language with the most lines of code |
| `worktree:api` | The [linked worktrees](listing.md#linked-worktrees) of the repository `api`, and `worktree:` all of them. They are only found with `--worktrees` |
| `has:Cargo.toml` | Repositories with this [file or directory](#by-file) |
| `bare:` | Bare repositories |
| `shallow:` | Shallow clones, which lack older commits. To get these: `gitter -f 'shallow:' fetch --unshallow` |

## By file

`has:` takes a path relative to the repository, and matches if it is there:

```sh
gitter exec -f 'has:Cargo.toml' cargo test
gitter ls -f 'has:.github/workflows'
gitter ls -f '!has:LICENSE && !bare:'     # without a license
```

- It looks at the files on disk. So those that Git ignores or does not track count too, and also a symbolic link whose target is missing.
- Bare repositories have no files on disk, so `has:` never matches them, and `!has:` always does.
- It takes no [`+`](#match-a-part-of-a-text), and no path that leaves the repository. If a name has a `+` at its start or end, put it in quotes: `has:"c++"`.
- On macOS and Windows, upper and lower case usually do not matter.

## By work that is not finished

| Filter | Matches |
| --- | --- |
| `dirty:` | Uncommitted changes, including new files |
| `changes:>20` | So many files with uncommitted changes. `changes:` alone is the same as `dirty:` |
| `unpushed:` | Commits of any local branch, or of a detached `HEAD`, that are on no remote. Also finds a branch that was never pushed. In a repository without a remote, that is every commit. Never matches a mirror |
| `ahead:` | Commits that the upstream does not have |
| `behind:` | Commits that are only in the upstream |
| `fetched:<7d` | The last fetch was less than 7 days ago. See [below](#when-was-the-last-fetch) |
| `stash:` | Stashed work |
| `state:` | An operation in progress. `state:rebase` matches only that one. The others are `merge`, `cherry-pick`, `revert`, `bisect` and `mailbox` (`git am`) |

- `changes:`, `ahead:`, `behind:`, `unpushed:` and `stash:` can have a number: `behind:3` for exactly 3, `behind:>5` for more, and `behind:<5` for fewer.
- `ahead:` and `behind:` never match a branch without an upstream.

### When was the last fetch?

`behind:` and others only know what was fetched last. `fetched:` says how old that is, with the same [ages](#by-branch-author-and-age) as `active:`:

```sh
gitter -j8 -f '!fetched:<7d && !remote:' fetch    # where it is older, or not known
```

Git does not always know the time, and `fetched:` never matches then:

- A new clone has none until the first `git fetch` or `git pull`.
- A fetch that fails removes the one before.
- Some programs fetch without leaving a time.

So write `!fetched:<7d`, which also finds these, and not `fetched:>7d`. Linked worktrees share what was fetched, so the latest time of all of them counts.

## By tag and release

| Filter | Matches |
| --- | --- |
| `tag:v1.2.0` | A tag on the current commit. `tag:` matches if there is any, and `tag:untagged` if there is none |
| `tags:v1.2.0` | Any tag, on whichever commit. `tags:` matches if there is any |
| `release:v1.+` | The [latest tag](placeholders.md#tags-and-releases) in the history of the current branch. `release:` matches if there is one, and `release:untagged` if there is none |
| `unreleased:` | Commits after that tag. It can have a number, as `behind:`. Without a tag, it never matches |

```sh
gitter ls -f 'unreleased:>10'    # due for a release?
gitter ls -f 'release:v1.+'      # still on version 1?
gitter ls -f '!tags:v1.2.0'      # where is this tag missing?
```

These four are different questions. For a project with the tags `v1.0.0` and `v2.0.0`, three commits after `v2.0.0`:

| Filter | Looks at | Matches |
| --- | --- | --- |
| `tag:v1.+` | Tags on the current commit | No |
| `tags:v1.+` | All tags | Yes, because of `v1.0.0` |
| `release:v1.+` | The nearest tag in the history | No, that is `v2.0.0` |
| `unreleased:` | Commits after that tag | Yes, there are three |

## By branch, author and age

| Filter | Matches |
| --- | --- |
| `branch:main` | The current branch. `branch:detached` matches if there is none, which includes repositories without commits |
| `branches:feature/login` | Any local branch with this name, whichever is the current one. `branches:` matches if there is any |
| `default:` | The current branch is the [default one](placeholders.md#the-default-branch) of the remote, such as `main` or `master`. If that is not known, it does not match |
| `upstream:origin/main` | The upstream of the current branch. `upstream:` matches if there is one |
| `upstream:gone` | An upstream that was deleted, which often means that the branch was merged |
| `author:+ada+` | The name or email of the author of the latest commit. `author:` alone matches repositories without commits, so `!author:` leaves them out |
| `user:ada@example.com` | The name or email that Git would use for a new commit, also from your global configuration. `user:` matches if there is any |
| `active:<7d` | A latest commit that is newer than 7 days. `active:>1y3mo` matches older ones, and `active:2d` those of that age, within one minute |

The units for `active:` and `fetched:` are `y`, `mo`, `d`, `h`, `mi` (minutes) and `s`. You can combine them.

`behind:`, `ahead:`, `unpushed:`, `upstream:`, `default:`, `tags:`, `release:` and `unreleased:` only know what was fetched last. Run `gitter fetch --prune` first, or use [`gitter ls --fetch`](listing.md#fetch-first).

## Match a part of a text

A text must match completely, unless it has a `+`. This does not work with `has:`:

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

## Combine filters

`&&` means that both must match, `||` that at least one must, and `!` that it must not. Parentheses group them:

```sh
gitter ls -f 'dirty: || unpushed: || stash:'
gitter ls -f 'behind:>5 && !state:'
gitter ls -f 'path:services+ && (branch:main || branch:release+)'
```

An empty filter is an error, so that a variable without a value, as in `-f "$FILTER"`, does not select every repository.

## Ignore repositories

If `gitter` should never touch some repositories, name them in a file called `.gitterignore`. Put it in the workspace, or in any directory below it. It has the format of [`.gitignore`](https://git-scm.com/docs/gitignore):

```text
# Every directory called legacy, at any depth
legacy

# Only the one next to this file
/scratch

# Everything in vendor, except vendor/ours
vendor/*
!vendor/ours
```

| Pattern | What it ignores |
| --- | --- |
| `name` | Directories with this name, at any depth |
| `/name` or `./name` | Only the one next to the file |
| `path/to/repo` | This path. A pattern with a `/` at the start or in the middle starts at the directory of the file |
| `*`, `?`, `[a-z]` | Any text, one character, or one of these characters, but never a `/` |
| `**` | Any number of directories: `libs/**/old`, `**/old`, `libs/**` |
| `!pattern` | Nothing: it brings back what a line above has ignored |
| `# text` | Nothing: it is a comment. For a name that starts with `#` or `!`, write `\#` or `\!` |

The last pattern that matches counts, and a file further down comes before those above it.

**To allow only some directories**, ignore the contents of the one above them. `gitter` does not look into an ignored directory at all, so `!` cannot bring back a repository in it:

```text
/*
!/apps
!/libs
```

**What is different from Git:**

- The patterns are only compared with directories, so `name` and `name/` are the same.
- `gitter` does not read `.gitignore`, your global ignore file, or a `.gitterignore` above the workspace.
- The file cannot ignore the directory it is in. If the workspace is a repository itself, leave it out with `--filter`.
- A pattern that is not valid is an error, so that no command runs where it should not.
