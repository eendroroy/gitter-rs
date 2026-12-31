[Usage guide](README.md)

# Recipes

Commands for common tasks, to copy and change. Try the ones that change something with `--dry-run` first. It goes right after `gitter`: `gitter --dry-run -f 'behind:' pull`.

To keep one of them, [save it under a name](configuration.md#saved-commands).

## See what needs attention

```sh
gitter ls -f 'dirty: || unpushed: || stash: || state:'
```

This lists repositories with uncommitted changes, commits that are on no remote, stashed work, or an unfinished merge or rebase. Add `--worktrees` to look into linked worktrees as well. To see which commits those are:

```sh
gitter -f 'unpushed:' log --oneline --branches --not --remotes
```

Branches that are merged can go. [`tidy`](running.md#delete-finished-branches) shows them first, and deletes them with `--delete`:

```sh
gitter -j8 fetch --prune
gitter tidy
gitter tidy --delete
```

If your team squashes its merges, add [`--squashed`](running.md#squash-merges).

## Update everything

```sh
gitter ls --fetch -f 'behind:' -t '{_repo_}  {_behind_}'
gitter -f 'behind: && !dirty:' pull --ff-only
```

`behind:` compares with what was fetched last, and `--fetch` fetches first. The filter also leaves out repositories without an upstream, in which `git pull` would fail.

To fetch only where [the last fetch](filters.md#when-was-the-last-fetch) is older than a day: `gitter -j8 -f '!fetched:<1d && !remote:' fetch`.

If some of them failed, for example because of the network, try only those again: `gitter --failed pull --ff-only`.

## Work with a group of repositories

```sh
gitter meta dump                                # record the repositories, if you have not yet
gitter meta label backend libs/api apps/server
gitter -f 'label:backend' fetch
```

See [labels](metafile.md#labels).

## Start a branch in several repositories

```sh
gitter --dry-run -f 'path:services/' switch -c release/1.2
gitter -f 'path:services/' switch -c release/1.2
gitter -f 'branch:release/1.2' push -u origin release/1.2
```

To go back to it later, wherever it exists: `gitter -f 'branches:release/1.2' switch release/1.2`.

## Go back to the default branch

```sh
gitter -f 'branch:release/1.2 && !dirty:' switch '{_default_}'
```

This switches to `main`, `master` or whatever [the default branch](placeholders.md#the-default-branch) is.

## Search the code of all repositories

```sh
gitter --hide-empty --ok-status 1 grep -n TODO
```

This shows [only the repositories that have something](running.md#hide-empty-results). To pass the result on, put the path of the repository in front of each line instead:

```sh
gitter --plain exec bash -c 'git grep -n TODO | sed "s|^|{_repo_}/|"'
```

```text
libs/api/main.py:1:TODO: tidy up
```

`git grep` ends with status 1 if it finds nothing, which the first command [accepts](running.md#a-status-can-be-an-answer). In the second, the status is the one of `sed`.

## See what is due for a release

```sh
gitter ls -f 'unreleased:' -s unreleased --reverse -t '{_repo_}  {_release_}  {_unreleased_}'
gitter -f 'unreleased:' log --oneline '{_release_}..'
```

The first lists the repositories with commits after their [latest tag](placeholders.md#tags-and-releases), and the second shows these commits.

## List your commits of the last week

```sh
gitter --hide-empty log --oneline --since=1.week --author=Ada
```

Or all in one list:

```sh
gitter --plain log --since=1.week --author=Ada --format='%h {_repo_} %s'
```

```text
7aa8908 apps/web Local work
07622c2 libs/api Add main
```

`git log` fails in a repository that has no commits yet.

## Run only where it makes sense

```sh
gitter exec -f 'has:Cargo.toml' cargo test
gitter exec -f 'has:package.json' npm outdated
```

## Find the repositories that differ

```sh
gitter --group exec -f 'has:rust-toolchain.toml' cat rust-toolchain.toml
gitter --group --ok-status 1 config --get user.email
```

[`--group`](running.md#compare-the-results) prints each answer once, with the repositories that gave it.

## Open the web page of a repository

```sh
gitter -f 'name:api' exec open '{_remote:w_}'
```

This needs `xdg-open` instead of `open` on Linux. The address is [a guess](placeholders.md#the-web-page) from the one of the remote.

## Find old or large repositories

```sh
gitter ls -f 'active:>1y' --sort time
gitter ls --sort size --reverse -t '{_size_}  {_repo_}' | head -5
```

## Change the address of a server

With a [metafile](metafile.md), change the addresses in it, and then let `gitter` [update the clones](metafile.md#update-addresses):

```sh
gitter meta sync --update-urls --dry-run
gitter meta sync --update-urls
```

Without one:

```sh
gitter -f 'remote:+old.example.com+' exec bash -c \
  'git remote set-url origin "$(git remote get-url origin | sed s/old.example.com/new.example.com/)"'
```

## Use another email for some repositories

```sh
gitter -f 'remote:+github.com+' config user.email ada@example.com
gitter ls -f 'remote:+github.com+ && !user:ada@example.com'   # is another one left?
```

## Move your workspace to another computer

```sh
gitter meta dump              # here: record the repositories
gitter meta sync --dry-run    # there, with a copy of .gitter.meta.toml: what would be cloned?
gitter meta sync
```

[`dump`](metafile.md#record-what-is-here-dump) records addresses and branches, not your work. So push your commits first: see [what needs attention](#see-what-needs-attention). Repositories without a remote are skipped. For private repositories, Git needs [a way to sign in](metafile.md#passwords) on the other computer.

## Clone all repositories of an organization

With the [command line of GitHub](https://cli.github.com):

```sh
gh repo list my-org --limit 200 --no-archived --json sshUrl --jq '.[].sshUrl' | gitter meta add -
gitter meta sync
```

With [that of GitLab](https://gitlab.com/gitlab-org/cli), for a group and the groups in it. The path after each address keeps the folders of the groups:

```sh
glab repo list --group my-group --include-subgroups --paginate --output json \
  --jq '.[] | "\(.ssh_url_to_repo) \(.path_with_namespace)"' | gitter meta add -
gitter meta sync --filter-blobs   # smaller clones, without the contents of old files
```

Run the first command again later to add new repositories; those that you have stay as they are. See [add many repositories](metafile.md#add-many-repositories) and [smaller clones](metafile.md#smaller-clones).

## Use the results in scripts

Add `--no-defaults` in a script, so that the [configuration file](configuration.md#without-defaults) of whoever runs it makes no difference. With `--json` and [jq](https://jqlang.org), it does not depend on the text output either:

```sh
gitter --no-defaults ls --json | jq -r '.[] | select(.dirty) | .path'
gitter --no-defaults ls --json | jq -r '.[] | [.path, .commit_count, .size_bytes] | @tsv'
```

`--json` before any other command gives [its results](running.md#get-the-results-as-json). This lists the repositories in which the tests fail:

```sh
gitter --json -j4 exec cargo test | jq -r '.[] | select(.status != 0) | .path'
```

For a plain list of directories, use a template:

```sh
gitter ls --align never -t '{_path:a_}{_name_}'
```

`gitter meta` exits with status 1 if a recorded repository [is missing or differs](metafile.md#what-the-rows-mean). So a script can stop there:

```sh
gitter meta || exit 1
```
