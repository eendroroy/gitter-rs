[Usage guide](README.md)

# Placeholders

Placeholders use the `{_tag_}` form and can appear in info templates, sort templates, command arguments, Bash snippets, and—when `--placeholder` is enabled—script contents. See `gitter help placeholders` for the same list on the command line. An unknown placeholder is left as it is, with a warning if it is in an info or sort template. The repository's own absolute path is `{_path:a_}{_name_}`.

In an info line, a value that the repository does not have is shown as `-`, and the branch of a repository without commits as `no commits`. Markers such as `{_dirty_}` or `{_state_}` are left out when they do not apply, together with the spaces around them. Commands, scripts and sort templates get an empty value instead, and `detached` as the branch if there is none.

| Placeholder | Value |
| --- | --- |
| `{_remote:n_}` | Remote name |
| `{_remote:f_}` | Fetch URL. A password in it is only for commands: output leaves it out |
| `{_remote:p_}` | Push URL, also without a password in output |
| `{_repo_}` | Path and name of the repository, relative to the workspace. An info line shows `./libs/api`, everything else gets `libs/api` |
| `{_name_}` | Repository directory name |
| `{_path:r_}` | Directory that contains the repository, relative to the workspace, ending in `/` (empty at the top) |
| `{_path:a_}` | Absolute path of the directory that contains the repository, ending in `/` |
| `{_nesting_}` | Number of directories between the workspace and the repository |
| `{_branch:n_}` | Current branch name |
| `{_branch:c_}` | Number of branches |
| `{_hash:f_}` | Full commit hash |
| `{_hash:N_}` | Commit hash truncated to `N` characters, e.g. `{_hash:8_}` |
| `{_commit:c_}` | Commit count |
| `{_author:e_}` | Latest commit author's email |
| `{_author:n_}` | Latest commit author's name |
| `{_time:r_}` | Age of the latest commit in one unit, e.g. `2 h` |
| `{_time:rc_}` | Age of the latest commit in more than one unit, e.g. `6 y 2 mo` |
| `{_time:a_}` | Absolute commit date and time |
| `{_dirty_}` | `dirty` if there are uncommitted changes, including new files |
| `{_bare_}` | `bare` for a bare repository |
| `{_size_}` | Repository size |
| `{_language_}` | Detected top language |
| `{_upstream_}` | Upstream tracking branch (empty if none) |
| `{_ahead_}` | Commits ahead of upstream |
| `{_behind_}` | Commits behind upstream |
| `{_labels_}` | [Labels](metafile.md#labels) from the metafile, separated by commas |
| `{_unpushed_}` | Commits of all local branches that are on no remote (empty for a mirror) |
| `{_state_}` | In-progress operation (merge, rebase, cherry-pick, ...) |
| `{_shallow_}` | `shallow` for a shallow clone |
| `{_remote:c_}` | Number of remotes |
| `{_worktree_}` | Name of the main repository of a [linked worktree](options.md#linked-worktrees), empty for others |
| `{_tag:c_}` | Number of tags |
| `{_worktree:c_}` | Number of linked worktrees |
| `{_stash:c_}` | Number of stash entries |
| `{_user:n_}` | Configured `user.name` |
| `{_user:e_}` | Configured `user.email` |
| `{_commit:s_}` | Latest commit summary |

## Placeholders in shell code

In `bash` snippets and `script --placeholder`, values are passed to the shell as `GITTER_PH_<n>` environment variables rather than pasted into the code, so repository content such as commit messages is not executed. Only plain numbers, such as a commit count, are pasted, so they can be used in arithmetic. Avoid feeding text values back into `eval`, a nested shell or an arithmetic expression.

`exec` does the same for the code given to a shell, as in `gitter exec sh -c 'echo {_name_}'`. The arguments of any other program, and of Git, get the plain values, so do not use a placeholder in an argument that is run as code, as in `env sh -c`, `ssh`, `python -c` or `git submodule foreach`.

A placeholder can be written bare, inside either kind of quotes, or in a heredoc. In PowerShell, a command whose path contains one needs the call operator and quotes: `& "./{_name_}/run.sh"`.
