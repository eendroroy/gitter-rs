[Usage guide](README.md)

# Placeholders

A placeholder such as `{_name_}` stands for a detail of each repository:

```sh
gitter exec echo '{_name_} is on {_branch:n_}'
gitter ls -t '{_repo_}  {_size_}'
gitter ls -s '{_language_}{_commit:c_}'
```

You can use them in:

- the arguments of Git commands and programs, and the code of `bash`
- the arguments of a script, and the script itself with [`--placeholder`](running.md#a-script-file)
- the [line about each repository](options.md#change-the-line), and the [order](options.md#sort)

`gitter help placeholders` shows the same list. A placeholder that `gitter` does not know is left as it is. In a line or an order, there is also a warning.

## Name and place

| Placeholder | Value |
| --- | --- |
| `{_repo_}` | Path and name of the repository, relative to the workspace. An info line shows `./libs/api`, everything else gets `libs/api` |
| `{_name_}` | Repository directory name |
| `{_path:r_}` | Directory that contains the repository, relative to the workspace, ending in `/` (empty at the top) |
| `{_path:a_}` | Absolute path of the directory that contains the repository, ending in `/` |
| `{_nesting_}` | Number of directories between the workspace and the repository |
| `{_labels_}` | [Labels](metafile.md#labels) from the metafile, separated by commas |
| `{_worktree_}` | Name of the main repository of a [linked worktree](options.md#linked-worktrees), empty for others |

The absolute path of the repository itself is `{_path:a_}{_name_}`.

## Branch and upstream

| Placeholder | Value |
| --- | --- |
| `{_branch:n_}` | Current branch name |
| `{_upstream_}` | Upstream tracking branch (empty if none) |
| `{_ahead_}` | Commits ahead of upstream |
| `{_behind_}` | Commits behind upstream |
| `{_unpushed_}` | Commits of all local branches that are on no remote (empty for a mirror) |
| `{_state_}` | In-progress operation (merge, rebase, cherry-pick, ...) |

## Latest commit

| Placeholder | Value |
| --- | --- |
| `{_hash:f_}` | Full commit hash |
| `{_hash:N_}` | Commit hash truncated to `N` characters, e.g. `{_hash:8_}` |
| `{_commit:s_}` | Latest commit summary |
| `{_author:n_}` | Latest commit author's name |
| `{_author:e_}` | Latest commit author's email |
| `{_time:r_}` | Age of the latest commit in one unit, e.g. `2 h` |
| `{_time:rc_}` | Age of the latest commit in more than one unit, e.g. `6 y 2 mo` |
| `{_time:a_}` | Absolute commit date and time |

## Remote and user

| Placeholder | Value |
| --- | --- |
| `{_remote:n_}` | Remote name |
| `{_remote:f_}` | Fetch URL. A password in it is only for commands: output leaves it out |
| `{_remote:p_}` | Push URL, also without a password in output |
| `{_user:n_}` | Configured `user.name` |
| `{_user:e_}` | Configured `user.email` |

## Contents

| Placeholder | Value |
| --- | --- |
| `{_dirty_}` | `dirty` if there are uncommitted changes, including new files |
| `{_language_}` | Detected top language |
| `{_size_}` | Repository size |
| `{_bare_}` | `bare` for a bare repository |
| `{_shallow_}` | `shallow` for a shallow clone |

## Numbers

| Placeholder | Value |
| --- | --- |
| `{_commit:c_}` | Commit count |
| `{_branch:c_}` | Number of branches |
| `{_tag:c_}` | Number of tags |
| `{_stash:c_}` | Number of stash entries |
| `{_remote:c_}` | Number of remotes |
| `{_worktree:c_}` | Number of linked worktrees |

## If there is no value

| Where | What you get |
| --- | --- |
| In the line about a repository | `-`, or `no commits` for the branch of a repository without commits. Markers such as `{_dirty_}` or `{_state_}` are left out, together with the spaces around them |
| In commands, scripts and orders | An empty text, or `detached` for the branch if there is none |

## Placeholders in shell code

In `bash` snippets and `script --placeholder`, values are passed to the shell as `GITTER_PH_<n>` environment variables rather than pasted into the code, so repository content such as commit messages is not executed. Only plain numbers, such as a commit count, are pasted, so they can be used in arithmetic. Avoid feeding text values back into `eval`, a nested shell or an arithmetic expression.

`exec` does the same for the code given to a shell, as in `gitter exec sh -c 'echo {_name_}'`. The arguments of any other program, and of Git, get the plain values, so do not use a placeholder in an argument that is run as code, as in `env sh -c`, `ssh`, `python -c` or `git submodule foreach`.

A placeholder can be written bare, inside either kind of quotes, or in a heredoc. In PowerShell, a command whose path contains one needs the call operator and quotes: `& "./{_name_}/run.sh"`.
