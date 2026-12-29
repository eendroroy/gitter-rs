[Usage guide](README.md)

# Recipes

Commands for common tasks. Try the ones that change something with `--dry-run` first: it goes right after `gitter`, as in `gitter --dry-run -f 'behind:' pull`.

To keep one of them, [save it under a name](commands.md#save-commands).

## See what needs attention

```sh
gitter ls -f 'dirty: || unpushed: || stash: || state:'
```

This lists repositories with uncommitted changes, commits that are on no remote, stashed work, or an unfinished merge or rebase. Add `--worktrees` to look into linked worktrees as well. To see which commits those are:

```sh
gitter -f 'unpushed:' log --oneline --branches --not --remotes
```

Branches that are merged can go. [`tidy`](commands.md#delete-finished-branches) shows them first, and deletes them with `--delete`:

```sh
gitter -j8 fetch --prune
gitter tidy
gitter tidy --delete
```

## Update everything

```sh
gitter ls --fetch -f 'behind:' -t '{_repo_}  {_behind_}'
gitter -f 'behind: && !dirty:' pull --ff-only
```

`behind:` compares with what was fetched last, and `--fetch` fetches first. The filter also leaves out repositories without an upstream, in which `git pull` would fail.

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

## Search the code of all repositories

```sh
gitter --plain bash 'git grep -n TODO | sed "s|^|{_repo_}/|"'
```

Each line starts with the path of the repository:

```text
libs/api/main.py:1:TODO: tidy up
```

`git grep` alone ends with status 1 if it finds nothing, which `gitter` would report as a failure. Here, the status is the one of `sed`.

## List your commits of the last week

```sh
gitter --plain log --since=1.week --author=Ada --format='%h {_repo_} %s'
```

```text
7aa8908 apps/web Local work
07622c2 libs/api Add main
```

`git log` fails in a repository that has no commits yet.

## Find old or large repositories

```sh
gitter ls -f 'active:>1y' --sort time
gitter ls --sort size --reverse -t '{_size_}  {_repo_}' | head -5
```

## Change the address of a server

```sh
gitter -f 'remote:+old.example.com+' bash \
  'git remote set-url origin "$(git remote get-url origin | sed s/old.example.com/new.example.com/)"'
```

If you have a metafile, run `gitter meta dump` afterwards to record the new addresses.

## Use another email for some repositories

```sh
gitter -f 'remote:+github.com+' config user.email ada@example.com
gitter ls -t '{_repo_}  {_user:e_}'   # check
```

## Move your workspace to another computer

```sh
gitter meta dump              # here: record the repositories
gitter meta sync --dry-run    # there, with a copy of .gitter.meta.toml: what would be cloned?
gitter meta sync
```

`dump` records addresses and branches, not your work. Push your commits first: see [what needs attention](#see-what-needs-attention). Repositories without a remote are skipped. Passwords in addresses are left out, so on the other computer, Git needs [a way to sign in](metafile.md#passwords) for private repositories. See [the metafile](metafile.md) for more.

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

Add `--no-defaults` in a script, so that the [configuration file](configuration.md#without-defaults) of whoever runs it makes no difference:

```sh
gitter --no-defaults ls --json
```

`gitter list --json` does not change with the layout of the text output. With [jq](https://jqlang.org):

```sh
gitter ls --json | jq -r '.[] | select(.dirty) | .path'
gitter ls --json | jq -r '.[] | [.path, .commit_count, .size_bytes] | @tsv'
```

`--json` before any other command gives its results. This lists the repositories in which the tests fail:

```sh
gitter --json -j4 exec cargo test | jq -r '.[] | select(.status != 0) | .path'
```

For a plain list of directories, use a template:

```sh
gitter ls --align never -t '{_path:a_}{_name_}'
```

`gitter meta` exits with status 1 if a recorded repository is missing, or has another remote or branch than the recorded one. So a script can stop there:

```sh
gitter meta || exit 1
```
