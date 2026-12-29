[Usage guide](../USAGE.md)

# Manage the workspace metafile

`meta` commands maintain `.gitter.meta.toml` in the workspace. `--file <FILE>` selects a different metafile, before or after the subcommand, relative to the current directory. `-C`/`--pwd` selects the workspace. To always use another name, set `file` below [`[defaults.meta]`](configuration.md#defaults-for-one-command) in your global configuration file: that one is in the workspace. Without a subcommand, `gitter meta` shows the status.

```sh
gitter meta [--json] [--fetch]
gitter meta init [--force] [--dry-run]
gitter meta add <URL> [-p|--path DIRECTORY] [-N|--name NAME] [-b|--branch BRANCH] [--label LABELS] [--clone] [--dry-run]
gitter meta remove <REPO>... [--dry-run]
gitter meta label <LABELS> [REPO...] [--dry-run]
gitter meta unlabel <LABELS> [REPO...] [--dry-run]
gitter meta dump [--prune|--replace] [--dry-run]
gitter meta sync [--no-checkout] [-j|--jobs N] [--dry-run]
gitter meta status [--json] [--fetch]
gitter meta list [--json]
```

A typical use is to record a workspace once, and to set it up again on another computer:

```sh
gitter meta dump   # record the repositories that are here
gitter meta sync   # elsewhere, with a copy of the metafile: clone them
gitter meta        # compare the metafile with what is there
```

The metafile is plain text, so you can also edit it:

```toml
version = 1

[[repos]]
path = "libs/api"
url = "https://example.com/team/api.git"
branch = "main"

[[repos]]
path = "tools/cli"
url = "https://example.com/team/cli.git"
```

`path` is relative to the workspace and must stay inside it. `branch` is optional.

- `init` creates an empty metafile. `--force` overwrites an existing file; `--dry-run` prints the target without writing.
- `add` records a remote URL. `--path` sets its parent directory within the workspace; `--name` sets the repository directory name (otherwise inferred from the URL). `--branch` records a branch, and `--clone` clones immediately and checks out that branch when provided.
- `remove` forgets one or more recorded repositories by path or unambiguous name; it does not delete directories from disk. A path is relative to the workspace, or absolute. Alias: `rm`.
- `label` gives recorded repositories one or more [labels](#labels), separated by commas, and `unlabel` takes them away. Name the repositories as for `remove`, or select them with `--filter`.
- `dump` records the repositories found in the workspace, and reports every entry it adds, updates or removes. Entries it does not find are kept: `--prune` removes those whose directories no longer exist, and `--replace` removes all of them, including repositories left out by `--filter` or `--max-depth`. `--replace` also overwrites a metafile that cannot be read. Repositories without a remote are skipped, as there is nothing to clone them from.
- `sync` clones the recorded repositories that are missing. It does not update the others; use `gitter pull` for that. `--jobs` sets parallel clone concurrency (default `4`, minimum `1`, or [your own default](configuration.md#defaults-for-one-command)), and can also go before `meta`: `gitter -j8 meta sync`; `--no-checkout` skips checking out recorded branches. It never clones through a symbolic link or into a git directory.
- `status` compares recorded repositories with the workspace and reports missing, dirty, wrong-remote, wrong-branch, and untracked repositories. A `wrong-branch` row says what is checked out instead: `on <branch>`, `HEAD is detached`, or `no commits yet`. `--json` prints the same results as an array, with the remote or branch it found in `actual` if that is a wrong one. If there is none, `actual` is `null` and `reason` says why: `no-remote`, `detached` or `no-commits`. Every entry has the keys `path`, `url`, `branch`, `status`, `actual` and `reason`; `url` and `branch` are `null` for an untracked repository. Totals always come in the same order. `--fetch` runs `git fetch` in all repositories first, for filters such as `behind:`; see [`gitter list --fetch`](commands.md#list-repositories).
- `list` prints recorded repositories, with their labels in the last column if there are any. `--json` prints them as an array. Alias: `ls`.
- `--dry-run` previews changes without writing or cloning, where supported.

`status`, `sync` and `list` follow `--filter`, so `gitter meta sync -f 'path:libs/'` clones only what belongs in `libs`. The filter checks the repository on disk. If it is not cloned yet, the filter checks its recorded path, name, URL and branch, and everything else counts as empty: `dirty:` does not match it, and `! dirty:` does. `dump` records only the repositories that match. `label` and `unlabel` change those that match. `init`, `add` and `remove` do not accept a filter.

## Labels

Labels group repositories that do not share a folder or a name:

```sh
gitter meta label backend libs/api apps/server   # by path or name
gitter meta label backend,daily libs/api         # several labels at once
gitter meta label libs -f 'path:libs/'           # all that match a filter
gitter meta unlabel daily libs/api               # take one away
gitter meta list                                 # which has which?
gitter -f 'label:backend && !dirty:' pull
gitter ls -t '{_repo_}  {_labels_}'
```

In the metafile, they are a list:

```toml
[[repos]]
path = "libs/api"
url = "https://example.com/team/api.git"
labels = ["backend", "libs"]
```

A label has letters, digits and any of `-_./`, and starts with a letter or digit. Do not put spaces after the commas. New labels are added to those that a repository already has. `dump` keeps the labels of the repositories that stay. `label:` reads `.gitter.meta.toml` in the workspace, and in `gitter meta` the one from `--file`.

A metafile with labels has `version = 2`. Versions of `gitter` before 0.6.0 do not know labels and refuse to read it, so that they cannot lose them.

## Output

All of them print one row per repository: what happened, its path, its recorded branch (`-` if there is none), and details such as the URL. `list` has no first column.

```text
ok            ./apps/web   main
wrong-branch  ./libs/api   main  on dev
missing       ./tools/cli  -
untracked     ./scratch
1 ok, 1 missing, 1 wrong-branch, 1 untracked
```

`list` ends with a column for the labels, if any repository has one:

```text
./libs/api   main  https://example.com/team/api.git  backend daily
./tools/cli  -     https://example.com/team/cli.git  -
```

Rows go to standard output and the totals to standard error, so the rows can be piped. A dry run says `clone` where a real one says `cloned`. `--align never` turns off the padding. `status` and `sync` exit with status 1 if there is a problem: a `missing`, `wrong-remote` or `wrong-branch` repository for `status`, a `wrong-remote` or `failed` one for `sync`. `dirty` and `untracked` are not problems.

Examples:

```sh
gitter meta init
gitter meta add https://example.com/team/api.git --branch main --clone
gitter meta add https://example.com/team/web.git --path apps --name web
gitter meta remove apps/web
gitter meta dump --prune
gitter meta sync --jobs 8 --dry-run
gitter meta status
gitter meta --fetch -f 'behind:'
gitter meta list --file workspace-repos.toml
```
