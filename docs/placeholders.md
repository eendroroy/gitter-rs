[Usage guide](README.md)

# Placeholders

A placeholder such as `{_name_}` stands for a detail of each repository:

```sh
gitter exec echo '{_name_} is on {_branch:n_}'
gitter ls -t '{_repo_}  {_size_}'
gitter ls -s '{_language_}{_commit:c_}'
```

You can use them in:

- the arguments of Git commands and programs, also in shell code
- the arguments of a script, and the script itself with [`--placeholder`](running.md#a-script-file)
- the [line about each repository](listing.md#change-the-line), and the [order](listing.md#sort)

A placeholder that `gitter` does not know is left as it is. In a line or an order, there is also a warning. `gitter help placeholders` shows the same list.

## Name and place

| Placeholder | Value |
| --- | --- |
| `{_repo_}` | Path and name of the repository, relative to the workspace. The line about a repository shows `./libs/api`, everything else gets `libs/api` |
| `{_name_}` | Name of its directory |
| `{_path:r_}` | Directory that contains it, relative to the workspace, ending in `/`. Empty at the top |
| `{_path:a_}` | The same as an absolute path. That of the repository itself is `{_path:a_}{_name_}` |
| `{_nesting_}` | Number of directories between the workspace and the repository |
| `{_labels_}` | [Labels](metafile.md#labels) from the metafile, separated by commas |
| `{_worktree_}` | Name of the main repository of a [linked worktree](listing.md#linked-worktrees), empty for others |

For the repository `/home/ada/work/libs/api` in the workspace `/home/ada/work`, these are:

| `{_repo_}` | `{_name_}` | `{_path:r_}` | `{_path:a_}` |
| --- | --- | --- | --- |
| `libs/api` | `api` | `libs/` | `/home/ada/work/libs/` |

## Branch and upstream

| Placeholder | Value |
| --- | --- |
| `{_branch:n_}` | Current branch |
| `{_default_}` | [Default branch](#the-default-branch) of the remote, such as `main` |
| `{_upstream_}` | Its upstream, empty if there is none |
| `{_ahead_}`, `{_behind_}` | Commits ahead of and behind the upstream, empty if there is none |
| `{_fetched:r_}` | Time since the last `git fetch` or `git pull`, such as `2 h`. Empty if it is [not known](filters.md#when-was-the-last-fetch) |
| `{_unpushed_}` | Commits of all local branches that are on no remote, empty for a mirror |
| `{_state_}` | Operation in progress: `merge`, `rebase`, `cherry-pick`, `revert`, `bisect` or `mailbox` |

### The default branch

Some repositories have `main`, and others `master`. `{_default_}` fits all of them:

```sh
gitter -f 'branch:feature/login' switch '{_default_}'
gitter ls -f '!default:'                  # where am I on another branch?
gitter log --oneline origin/HEAD..        # what is not in it?
```

As in the last line, `origin/HEAD` is enough where Git takes any commit. `switch` needs the name.

- It is what the remote said when you cloned or fetched, as `gitter` does not ask it. If there are several remotes, the one of the current branch counts, or else `origin`.
- If it is not known, as without a remote, the value is empty. Commands such as `git switch ''` then fail, and change nothing.
- If the remote has renamed it, you still get the old name. To update it everywhere: `gitter -f '!remote:' remote set-head origin --auto`.

## Tags and releases

| Placeholder | Value |
| --- | --- |
| `{_tag:n_}` | The tag on the current commit, or `untagged` if there is none |
| `{_release_}` | The latest tag in the history of the current branch, or `untagged` if there is none |
| `{_unreleased_}` | Number of commits that came after it, empty if there is no tag |

```sh
gitter ls -f 'unreleased:' -s unreleased -r -t '{_repo_}  {_release_}  {_unreleased_}'
gitter -f 'unreleased:' log --oneline '{_release_}..'   # what would be in the next release?
```

```text
./libs/api   v1.4.0  12
./tools/cli  v0.9.2   3
```

Between two releases, there is no tag on the current commit. So `{_tag:n_}` says which version is checked out, and `{_release_}` which one was the last:

```text
A -- B -- C -- D -- E
     |         |
   v1.3.0    v1.4.0
```

| You are on | `{_tag:n_}` | `{_release_}` | `{_unreleased_}` |
| --- | --- | --- | --- |
| A | `untagged` | `untagged` | empty |
| B | `v1.3.0` | `v1.3.0` | 0 |
| C | `untagged` | `v1.3.0` | 1 |
| E | `untagged` | `v1.4.0` | 1 |

- A release is only a tag here, not one on GitHub or GitLab. All tags count, also one such as `nightly`. Both are what `git describe --tags` finds: if a commit has several, the newest one with a message, or else the first by name.
- A tag on another branch, such as a release branch, is not in the history, so it does not count. Neither does one that was not fetched, or that a shallow clone does not reach.
- In a repository with a long history, this can take a moment.

## Latest commit

| Placeholder | Value |
| --- | --- |
| `{_hash:f_}` | Full hash |
| `{_hash:8_}` | The first 8 characters of it, or any other number |
| `{_commit:s_}` | First line of the message |
| `{_author:n_}`, `{_author:e_}` | Name and email of the author |
| `{_time:r_}` | Age in one unit, such as `2 h` |
| `{_time:rc_}` | Age in more than one unit, such as `6 y 2 mo` |
| `{_time:a_}` | Date and time |

## Remote and user

| Placeholder | Value |
| --- | --- |
| `{_remote:n_}` | Name of the remote. If there are several, the first by name |
| `{_remote:f_}`, `{_remote:p_}` | Its fetch and push URL. A password in it is only for commands: output leaves it out |
| `{_remote:w_}` | [Web page](#the-web-page) that probably belongs to the fetch URL, without a password. Empty for a local path |
| `{_user:n_}`, `{_user:e_}` | Configured `user.name` and `user.email` |

### The web page

```sh
gitter -f 'name:api' exec open '{_remote:w_}'    # on Linux: xdg-open
```

`gitter` makes the address from the fetch URL, and does not check it:

| `{_remote:f_}` | `{_remote:w_}` |
| --- | --- |
| `git@github.com:team/api.git` | `https://github.com/team/api` |
| `ssh://git@git.example.com:2222/team/api.git` | `https://git.example.com/team/api` |
| `https://example.com:8443/team/api.git` | `https://example.com:8443/team/api` |

This fits GitHub, GitLab, Codeberg and many others. It is wrong if a server has its pages somewhere else, or if the host is a short name from your `~/.ssh/config`, such as `github-work`.

## Contents and numbers

| Placeholder | Value |
| --- | --- |
| `{_dirty_}` | `dirty` if there are uncommitted changes, including new files |
| `{_changes_}` | Number of files with uncommitted changes, empty for a bare repository. Each new file counts, also in a new directory |
| `{_bare_}`, `{_shallow_}` | `bare` for a bare repository, `shallow` for a shallow clone |
| `{_language_}` | Language with the most lines of code |
| `{_size_}` | Size of what Git stores, without the files in the working tree |
| `{_commit:c_}` | Number of commits in the current branch |
| `{_branch:c_}`, `{_tag:c_}`, `{_stash:c_}`, `{_remote:c_}`, `{_worktree:c_}` | Number of branches, tags, stash entries, remotes and linked worktrees |

## If there is no value

| Where | What you get |
| --- | --- |
| In the line about a repository | `-`, or `no commits` for the branch of a repository without commits. A tag and a release are `untagged`. Markers such as `{_dirty_}` or `{_state_}` are left out, together with the spaces around them |
| In commands, scripts and orders | An empty text, or `detached` for the branch and `untagged` for the tag and the release if there is none |

## Placeholders in shell code

Branch names and commit messages come from other people, so they must not run as code. In `script --placeholder`, and in code given to a shell as in `gitter exec sh -c 'echo {_name_}'`, the shell gets the values as environment variables (`GITTER_PH_<n>`). Only plain numbers, such as a commit count, are pasted, so you can calculate with them.

- You can write a placeholder bare, inside either kind of quotes, or in a heredoc. In PowerShell, a command whose path contains one needs the call operator and quotes: `& "./{_name_}/run.sh"`.
- Do not pass the values on to `eval`, another shell or an arithmetic expression.
- Git and all other programs get the plain values. So do not use a placeholder in an argument that they run as code, as in `env sh -c`, `ssh`, `python -c` or `git submodule foreach`.
