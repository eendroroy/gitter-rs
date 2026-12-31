[Usage guide](README.md)

# The metafile

The metafile is a list of your repositories, with their addresses and branches. With it, you can:

- clone the same repositories on another computer
- see which ones are missing, or on another branch
- group them with [labels](#labels)

It is the file `.gitter.meta.toml` in the workspace. All commands for it start with `gitter meta`.

## In short

```sh
gitter meta dump   # record the repositories that are here
gitter meta sync   # elsewhere, with a copy of the metafile: clone them
gitter meta        # compare the metafile with what is there
```

Commands that change something have `--dry-run`, which shows what would happen. [Commands and options](commands.md#commands) lists all of them.

## The file

It is plain text, so you can also edit it:

```toml
version = 1

[[repos]]
path = "libs/api"
url = "https://example.com/team/api.git"
branch = "main"

[[repos]]
path = "tools/cli"
url = "https://example.com/team/cli.git"
labels = ["backend", "daily"]
```

| Setting | What it is |
| --- | --- |
| `path` | Where the repository is. Relative to the workspace, and inside it |
| `url` | Where to clone it from |
| `branch` | The branch to check out. Optional |
| `labels` | Its [labels](#labels). Optional |
| `clone` | How to make a [smaller clone](#smaller-clones). Optional |

Control characters, such as line breaks, are not possible: `gitter` then refuses the whole file.

**Another file:** `--file <FILE>` names another metafile, relative to the current directory. To always use another name, set `file` below [`[defaults.meta]`](configuration.md#defaults-for-one-command) in your global configuration file, relative to the workspace. Only `gitter meta` uses these: with other commands, the filter `label:` reads `.gitter.meta.toml` in the workspace.

**Version:** `gitter` sets `version` to the oldest one that can hold what is recorded: 2 for a file with labels, which needs `gitter` 0.6.0, and 3 for one with `clone`, which needs 0.7.0. Older ones refuse to read it.

## Fill it

### Start: init

```sh
gitter meta init
```

This creates an empty metafile. `--force` overwrites one that exists. `dump` and `add` create the file too.

### Record what is here: dump

```sh
gitter meta dump
gitter meta dump --prune
```

This records the repositories in the workspace, and shows every entry that it adds, updates or removes. With `--filter`, it records only those that match.

| Option | What happens to entries that `dump` does not find |
| --- | --- |
| none | They stay |
| `--prune` | Those whose directory no longer exists are removed |
| `--replace` | All are removed, also those that `--filter` or `--max-depth` left out. It also overwrites a metafile that cannot be read |

Labels and `clone` stay. Some repositories are skipped, and the row says why:

- those without a remote, as there is nothing to clone them from
- those that `gitter` [cannot open](running.md#repositories-that-cannot-be-opened). They keep their entry, also with `--replace`
- those with a path, URL or branch that the metafile cannot have, such as a path with a backslash on Linux or macOS

If a directory cannot be opened, there is a warning. The entries for it and what is in it stay, also with `--prune` and `--replace`, as nobody knows whether they are gone.

### Add one or many: add

```sh
gitter meta add https://example.com/team/api.git
gitter meta add https://example.com/team/web.git --path apps --name web
gitter meta add https://example.com/team/api.git --branch main --clone
```

| Option | Meaning |
| --- | --- |
| `-p`, `--path <DIRECTORY>` | The directory in the workspace to put it in |
| `-N`, `--name <NAME>` | The name of its directory. Without it, the name in the address |
| `-b`, `--branch <BRANCH>` | The branch to record |
| `--label <LABELS>` | [Labels](#labels), separated by commas |
| `--clone` | Also clone it now, and check out the branch |

### Add many repositories

With `-` instead of an address, `add` reads a list from standard input. Each line has an address. The path of the repository in the workspace can follow after a space. Without it, the repository gets the name in the address:

```text
# Empty lines and lines that start with # do not count.
https://example.com/team/api.git
https://example.com/team/web.git apps/web
```

```sh
gitter meta add - --dry-run < repos.txt   # what would be added?
gitter meta add - < repos.txt
gitter meta sync                          # clone them
```

- `--path`, `--branch` and `--label` count for the whole list: with `--path libs`, the second one above goes to `libs/apps/web`. `--name` and `--clone` are only for a single repository, and are refused here with status 2.
- If any line is wrong, `gitter` shows all wrong lines and records nothing.
- Repositories that are recorded already, with the same path and address, stay as they are and count as `ok`. So you can read a list again later to add only what is new.

The [recipes](recipes.md#clone-all-repositories-of-an-organization) show how to get such a list from GitHub or GitLab.

### Forget: remove

```sh
gitter meta remove apps/web
```

This removes one or more entries. The directories stay on disk. Name a repository by its path in the workspace, its absolute path, or its name if only one has it. `rm` is short for `remove`.

## Labels

Labels group repositories that do not share a directory or a name:

```sh
gitter meta label backend libs/api apps/server   # by path or name
gitter meta label backend,daily libs/api         # several at once, without a space
gitter meta label libs -f 'path:libs/'           # all that match a filter
gitter meta unlabel daily libs/api               # take one away
```

Then use them in a [filter](filters.md), or show them:

```sh
gitter -f 'label:backend && !dirty:' pull
gitter ls -t '{_repo_}  {_labels_}'
```

- A label has letters, digits and any of `-_./`, and starts with a letter or digit.
- New labels are added to those that a repository already has.
- Name the repositories, or use `--filter`. With none or both, nothing happens, and the [exit status](running.md#exit-status) is 2.

## Use it

### Clone what is missing: sync

```sh
gitter meta sync --dry-run
gitter meta sync
gitter meta sync -f 'path:libs/'   # only what belongs in libs
```

This clones the recorded repositories that are missing, and checks out their branch. It does not pull in the others: use `gitter pull` for that. It never clones through a symbolic link or into a Git directory.

| Option | Meaning |
| --- | --- |
| `-j`, `--jobs <N>` | How many to clone at once, instead of 4 |
| `--no-checkout` | Do not check out the recorded branch |
| `--filter-blobs`, `--depth <N>` | Make [smaller clones](#smaller-clones) |
| `--update-urls` | [Update the addresses](#update-addresses) of existing clones |

### Update addresses

If the metafile has another address than a clone, for example after a server got another name, `status` and `sync` call it `wrong-remote`. `--update-urls` gives the clone the recorded one:

```sh
gitter meta sync --update-urls --dry-run
gitter meta sync --update-urls
```

```text
updated  ./libs/api  main  https://old.example.com/team/api.git -> https://new.example.com/team/api.git
```

- **Look at the dry run first**, above all if the metafile comes from someone else. Git then fetches from the new address, and pushes your work to it. So this cannot be a default.
- A name or password in the old address is not taken to the new one. See [how to sign in](#passwords).
- With several remotes, it changes the first by name, which is also the one that is compared. A separate address for pushing stays, and the row says so.
- A repository without a remote stays `wrong-remote`.
- If Git replaces an address because of `url.<base>.insteadOf`, both count as right: the one in the configuration, and the one that Git uses.
- `sync` still clones what is missing. To leave that out, use a filter such as `-f 'remote:+old.example.com+'`.

### Compare: status

```sh
gitter meta
gitter meta status --fetch -f 'behind:'
```

```text
ok            ./apps/web   main
wrong-branch  ./libs/api   main  on dev
missing       ./tools/cli  -
untracked     ./scratch
1 ok, 1 missing, 1 wrong-branch, 1 untracked
```

`--fetch` [fetches first](listing.md#fetch-first), for filters such as `behind:`.

### Show: list

```sh
gitter meta list
```

```text
./libs/api   main  https://example.com/team/api.git  backend daily
./tools/cli  -     https://example.com/team/cli.git  -
```

The last column has the labels. It is only there if any repository has one.

### What the rows mean

Each row has a word, the path, the recorded branch (`-` if there is none), and details. A dry run says `clone` or `update` where a real one says `cloned` or `updated`. The last column here says which command exits with status 1 because of the row.

| Word | Meaning | Status 1 |
| --- | --- | --- |
| `ok` | As recorded | |
| `missing` | Not on disk | `status` |
| `wrong-branch` | On another branch: `on <branch>`, `HEAD is detached`, or `no commits yet` | `status` |
| `updated` | Got [the recorded address](#update-addresses) | |
| `wrong-remote` | Has [another address](#update-addresses) | `status`, `sync` |
| `failed` | `gitter` cannot open or clone it | `status`, `sync` |
| `dirty` | Has uncommitted changes | |
| `untracked` | On disk, but not in the metafile | |

### Filters

`status`, `sync`, `list`, `dump`, `label` and `unlabel` follow `--filter`. `init`, `add` and `remove` do not accept one.

The filter checks the repository on disk. If it is not cloned yet, the filter checks its recorded path, name, URL and branch, and everything else counts as empty: `dirty:` and `has:` do not match it, and `!dirty:` does.

### As JSON

`gitter meta --json` and `gitter meta list --json` print an array:

| Command | Fields of each entry |
| --- | --- |
| `status` | `path`, `url`, `branch`, `status`, `actual`, `reason` |
| `list` | `path`, `url`, `branch`, `labels`, `clone` |

- `status` is the word from the table above.
- `actual` is the remote or branch that is there, if it is a wrong one. If there is none, it is `null`, and `reason` says why: `no-remote`, `detached` or `no-commits`.
- For a `failed` repository, `reason` is the message.
- For an `untracked` one, `url` and `branch` are `null`.

## Smaller clones

Large repositories take less time and space if `sync` leaves something out:

| Option of `sync` | In the metafile | What you get |
| --- | --- | --- |
| `--filter-blobs` | `clone = "blobless"` | All commits, but the contents of old files only when a command needs them. Git then gets them from the remote |
| `--depth 1` | `clone = "shallow"` | Only the last commit of each branch. `git log` shows nothing older. `--depth 50` gets the last 50 |

If you work in a repository, `--filter-blobs` is usually the better choice, as its history is complete.

The options are for all repositories that `sync` clones, and win over the metafile, in which you choose for each. Repositories that are already cloned do not change. Git ignores all this if the address is a local path instead of a URL, and `--filter-blobs` if the server does not support it.

## Passwords

An address can have a password or token in it, such as `https://user:token@example.com/team/api.git`. The metafile is there to be shared, so `dump` and `add` leave it out, and record `https://example.com/team/api.git`.

- For `http` and `https`, they leave out the name too, as it can be the token. `ssh://git@example.com` keeps the name.
- `add` then prints a warning. `add --clone` still clones with the address that you gave.
- `add` refuses an address if it cannot tell a password from the path, such as `https://user:12/ab@example.com/api.git`. Write `%2F` for a `/` in a password, and `%40` for an `@` in a password or path.
- The repositories themselves do not change. `status` and `sync` do not compare names and passwords, so a repository that has them is `ok`.

**To clone private repositories**, let Git sign in without a question, as several clones run at once. Use one of these:

- A [credential helper](https://git-scm.com/docs/gitcredentials), which remembers your password or token
- Addresses for SSH, such as `git@example.com:team/api.git`, and an SSH agent

**If your metafile already has a password**, `gitter` prints a warning, and `sync` still uses it. `gitter meta dump` removes it, also from entries that are not on this computer. If other people can read the file, change the password: older versions of the file still have it, for example in the Git history.
