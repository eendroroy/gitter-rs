# Usage

`gitter` discovers Git repositories beneath a workspace directory and runs an operation in each one. Unless overridden with `--pwd`, the current directory is the workspace.

```text
gitter [OPTIONS] <COMMAND>
gitter [OPTIONS] <GIT_ARGS>...
```

Run `gitter --help` or `gitter <COMMAND> --help` for command-line help. See the [changelog](CHANGELOG.md) for what changed in each release.

Contents:

- [Quick start](#quick-start)
- [Common options](#common-options): [sorting and templates](#sorting-and-templates), [several at once](#several-at-once), [exit status](#exit-status)
- [Commands](#commands): [list](#list-repositories), [git](#run-git-commands), [exec](#run-an-arbitrary-program), [bash](#evaluate-a-bash-snippet), [script](#run-a-script-file), [meta](#manage-the-workspace-metafile), [completion](#generate-shell-completions), [help](#show-help)
- [Filter expressions](#filter-expressions)
- [Placeholders](#placeholders)
- [Ignore repositories](#ignore-repositories)

## Quick start

```sh
cd ~/work                       # a directory with repositories in it
gitter ls                       # which repositories are there?
gitter ls -f 'dirty: || ahead:' # which have uncommitted or unpushed work?
gitter --dry-run pull           # what would run?
gitter pull                     # run `git pull` in each of them
```

`gitter ls` prints a line for each repository, with its path, branch, latest commit, the age of that commit and its author:

```text
scratch   main  8c5c2e75  2 h  Ada Lovelace
apps/web  main  1d86c6ac  3 d  Ada Lovelace
libs/api  dev   f2e91f8e  4 d  Ada Lovelace
```

Commands print that line, the command, and then what the command prints:

```text
libs/api  dev  f2e91f8e  4 d  Ada Lovelace
$ git status -s
?? notes.txt
```

## Common options

These options can be used with repository commands and may appear before or after the command name. A value can follow its short option directly: `-d3` is the same as `-d 3`.

| Option | Explanation |
| --- | --- |
| `-C`, `--pwd <DIRECTORY>` | Search this workspace directory instead of the current directory. |
| `-d`, `--max-depth <N>` | How deep to look for repositories: `1` finds those directly in the workspace, `2` also those one directory further down, and so on. Defaults to `2`. Repositories inside other repositories are found too. |
| `-f`, `--filter <EXPRESSION>` | Include only repositories matching a filter expression. |
| `-t`, `--info-template <TEMPLATE>` | Set the repository information line. Supports placeholders. Defaults to `{_repo_}  {_branch:n_}  {_hash:8_}  {_time:r_}  {_author:n_}  {_bare_}`. |
| `-s`, `--sort <ORDER>` | Sort by a detail, such as `time` or `size`, or by a template. Defaults to `path`: the least nested first, then by path and name. See [sorting and templates](#sorting-and-templates). |
| `-r`, `--reverse` | Reverse the selected sort order. |
| `-a`, `--align <WHEN>` | Align output columns: `always` or `never`. Defaults to `always`. |
| `-c`, `--show-command <WHEN>` | Show or hide the executed command: `always` or `never`. Defaults to `always`. |
| `-i`, `--show-info <WHEN>` | Show or hide each repository's information line: `always` or `never`. Defaults to `always`. |
| `-q`, `--quiet` | Hide the child command's standard output. |
| `--color <WHEN>` | Color `gitter`'s own output: `auto`, `always` or `never`. Defaults to `auto`, which colors standard output and standard error separately, each only if it goes to a terminal, and follows `NO_COLOR` and `CLICOLOR_FORCE`. Commands that `gitter` runs decide on their own colors. |
| `-j`, `--jobs <N>` | For `git`, `exec`, `bash` and `script`: run in `N` repositories at once. Defaults to `1`. See [several at once](#several-at-once). |
| `--fail-fast` | For `git`, `exec`, `bash` and `script`: skip the remaining repositories after a failure. See [exit status](#exit-status). |
| `--plain` | For `git`, `exec`, `bash` and `script`: print only what the commands print, without the repository and command lines. |
| `-n`, `--dry-run` | For `git`, `exec`, `bash` and `script`: print each repository and command without running it. For `meta init`, `add`, `remove`, `dump` and `sync`: show what would change, without changing it. |

Put `--dry-run`, `--jobs`, `--fail-fast` and `--plain` before the command or Git arguments (`gitter --dry-run pull`) or right after the subcommand (`gitter exec --dry-run cargo test`). Anything after the Git arguments or program name is passed through to it: `gitter -j4 fetch` fetches in four repositories at once, while `gitter fetch -j4` gives `-j4` to Git. For `meta`, `--dry-run` can go before `meta`, after it, or after its subcommand: `gitter --dry-run meta sync`, `gitter meta --dry-run sync` and `gitter meta sync --dry-run` are the same. `meta sync` has a `--jobs` of its own, which goes after `sync`.

Before the command, write a value that is also the name of a command with `=`: `gitter --pwd=script list` for a directory called `script`. After the command, `gitter list -C script` works too.

### Sorting and templates

```sh
gitter ls --sort time --reverse   # the latest commit first
gitter ls -s size -t '{_repo_}  {_size_}'
gitter ls -s '{_language_}{_commit:c_}'
```

`--sort` takes one of these names, or a template:

| Name | Order | Same as the template |
| --- | --- | --- |
| `path` | Least nested first, then by path and name | `{_nesting_}{_path:r_}{_name_}` |
| `name`, `branch`, `author`, `language`, `remote` | By text; `remote` is the fetch URL | `{_name_}`, `{_branch:n_}`, `{_author:n_}`, `{_language_}`, `{_remote:f_}` |
| `time` | Oldest latest commit first | `{_time:a_}` |
| `size` | Smallest first | `{_size_}` |
| `commits`, `ahead`, `behind`, `stash` | Lowest number first | `{_commit:c_}`, `{_ahead_}`, `{_behind_}`, `{_stash:c_}` |

A template is compared one placeholder after the other: numbers, sizes and times by their value, everything else as text. Any other text in it makes no difference. The ages `{_time:r_}` and `{_time:rc_}` put the latest commit first. Repositories without a value come first, and those with equal values are sorted by path. `--reverse` turns all of this around.

In `--info-template`, spaces separate the columns. For a space that belongs to a column, write `\s`:

```sh
gitter ls -t '{_name_}\son\s{_branch:n_}  {_dirty_}'
```

```text
scratch on main
api     on dev   dirty
```

### Several at once

```sh
gitter -j8 fetch
gitter exec -j4 cargo test
```

With `--jobs`, commands run in several repositories at the same time. The results are printed in the usual order, and the output of each repository stays in one piece. So a repository is shown when its command and those of all repositories before it are done.

- Commands do not write to the terminal directly, so most of them leave out colors and progress bars. To get Git's colors, use for example `gitter -j8 -- -c color.ui=always status`.
- Commands get no input. Without `--jobs`, run those that may ask for something, such as a password.
- Programs that use the whole computer by themselves, such as builds, may not get faster.

### Exit status

| Status | Meaning |
| --- | --- |
| `0` | Everything worked, or there was nothing to do |
| `1` | A command failed in a repository, `meta` found a problem, or `gitter` could not do its work, for example because of an invalid filter |
| `2` | The options or arguments are wrong |

`git`, `exec`, `bash` and `script` run in every selected repository even if some fail. The failures are then listed on standard error with a total, and `gitter` exits with status 1 if the command failed or could not be started in any repository. This includes commands that use a non-zero status as an answer, such as `git diff --quiet` or `grep` without a match. A dry run does not run the command, so it reports no command failures, only how many repositories there are.

```text
failed  libs/api  exit status 1
failed  tools/x   not started: No such file or directory
4 ok, 2 failed
```

With `--fail-fast`, no further repositories are started after the first failure, and the total says how many were skipped: `2 ok, 3 skipped, 1 failed`. With `--jobs`, commands that are already running may finish, so there can be more than one failure.

If no repository is found, or none matches the filter, `gitter` says so on standard error and exits with status 0. `list --json` prints `[]` instead.

An empty line separates the repositories, except in a dry run and with `-q`. With `--plain`, standard output holds only what the commands print: `gitter --plain exec cat VERSION | sort -u`. It is short for `--show-info never --show-command never`. If you also give one of these options, that option decides: `--plain --show-info always` hides only the commands. A dry run still shows the commands.

The command after `$` is quoted for POSIX shells such as `sh`, `bash` and `zsh`, so you can copy it. It shows the values of placeholders as plain text, even inside code for a shell, so check it before you paste it if a name may contain special characters.

`-q` does not hide standard error or the command and repository information lines; use `--show-command never` and/or `--show-info never` to hide those separately.

## Commands

### List repositories

```sh
gitter list
gitter ls
gitter l
```

Lists discovered repositories and their information. The aliases are `ls` and `l`.

```sh
gitter list --pwd ~/work --max-depth 4
gitter list --filter 'branch:main && ! dirty:'
gitter list --sort time --reverse
gitter list --info-template '{_path:r_}{_name_} ({_branch:n_})'
gitter list --align never
```

```sh
gitter list --long
```

`-l` or `--long` prints all details of each repository, on a line each:

```text
libs/api
  path      /home/ada/work/libs/api
  branch    dev
  upstream  origin/dev  2 ahead, 0 behind
  status    uncommitted changes
  commit    f2e91f8e  Read the port from the settings
  author    Ada Lovelace <ada@example.com>
  date      2026-12-24 09:30:12  4 d ago
  remote    origin  git@example.com:libs/api.git
  counts    182 commits, 4 contributors, 5 branches, 12 tags, 1 stash, 0 linked worktrees
  code      5120 lines  Rust 4800, TOML 200, Shell 120
  size      4.2M
  user      Ada Lovelace <ada@example.com>
```

`commit`, `author` and `date` describe the latest commit, and `user` is the name and email that Git would use for a new one. Every remote has a line, with its push URL if that is another one. Contributors are the authors of the commits in the current branch, told apart by email; a `.mailmap` file joins the addresses of one person. `code` counts the lines of code per language in the working tree, without empty lines, comments and ignored files. `status` also names an operation in progress, such as a merge, and says if the repository is bare or a shallow clone. A value that the repository does not have is shown as `-`. `--sort` and `--filter` work as usual, while `--info-template` and `--align` make no difference.

```sh
gitter list --json
```

`--json` prints an array with every repository property; absent values are `null`. `branch` is `null` when HEAD is detached (`detached` is `true`) or the repository has no commits (`detached` is `false`). `path` is relative to the working directory, and `.` for a repository that is the working directory itself. `remotes` lists every remote, `remote` only the first by name. `commit.time` is in the local time zone, and `commit.timestamp` has the same time in seconds since 1970. `size` is a text for people, and `size_bytes` the same as a number. `languages` lists every language with its lines of code, and `language` is the first of them. `--json` and `--long` also read all files and the whole history to count lines, commits and contributors, so they can be slower than a plain list.

### Run Git commands

The `git` command runs Git once in each discovered repository. It has the alias `g`.

```sh
gitter git status --short
gitter g log -1 --oneline
gitter -- status --short
gitter -f 'branch:main' git pull
```

Git arguments can also be provided without a subcommand; they are treated as `git` arguments:

```sh
gitter status --short
gitter -C ~/work -d 4 log -1
```

If the first word is neither a command of `gitter` nor of Git, but looks like one of `gitter`, such as `gitter lst`, nothing runs and `gitter` suggests the right one. This also applies to options such as `--dryrun`. `gitter git lst` and `gitter -- lst` pass everything to Git in any case.

Use `--` when a Git option conflicts with a `gitter` option or should be passed literally:

```sh
gitter -- -c color.ui=never log -1
```

### Run an arbitrary program

`exec` runs a program in each repository. The alias is `e`. Placeholders may be used in the program arguments. Everything after the program name goes to the program, including flags that `gitter` also has: `gitter exec head -n 5 README.md`.

```sh
gitter exec cargo test
gitter e echo '{_name_} is in {_path:a_}'
gitter exec --filter 'name:service+' cargo test --workspace
```

### Evaluate a Bash snippet

`bash` evaluates a command string using `bash -c` in each repository. The alias is `b`. Use `script` for larger scripts or other shells.

```sh
gitter bash 'git status --short'
gitter b 'printf "%s\n" "{_name_}"'
gitter bash 'git status --short | head -5'
```

### Run a script file

`script` runs a script file in each repository using the selected shell. The alias is `s`. By default, the shell is taken from `$SHELL`, falling back to Bash. Supported shells are `bash`, `elvish`, `fish`, `powershell`, and `zsh`.

```sh
gitter script ./maintenance.sh
gitter s ./maintenance.sh --shell zsh
gitter script ./show-repo.sh --placeholder
gitter script ./show-repo.sh --shell fish --placeholder --quiet
gitter script ./release.sh --shell bash -- 1.2.0 '{_name_}' --force
```

Arguments for the script go after `--`, so that they are not mistaken for options of `gitter`. They can contain placeholders, with or without `--placeholder`. The script gets the values as plain text: in `$1`, `$2` and so on for Bash and Zsh, `$argv` for Fish, and `$args` for Elvish and PowerShell. With `--placeholder`, PowerShell takes arguments only by position, not by name (`-Name value`).

Use `-P` or `--placeholder` to evaluate placeholders in the script contents before running the script. Without it, the script file is run as-is. The script runs in the directory of each repository.

### Manage the workspace metafile

`meta` commands maintain `.gitter.meta.toml` in the workspace. `--file <FILE>` selects a different metafile, before or after the subcommand. `-C`/`--pwd` selects the workspace. Without a subcommand, `gitter meta` shows the status.

```sh
gitter meta
gitter meta status [--json]
gitter meta init [--force] [--dry-run]
gitter meta add <URL> [-p|--path DIRECTORY] [-N|--name NAME] [-b|--branch BRANCH] [--clone] [--dry-run]
gitter meta remove <REPO>... [--dry-run]
gitter meta dump [--prune|--replace] [--dry-run]
gitter meta sync [--no-checkout] [-j|--jobs N] [--dry-run]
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
- `remove` forgets one or more recorded repositories by path or unambiguous name; it does not delete directories from disk. Alias: `rm`.
- `dump` records the repositories found in the workspace, and reports every entry it adds, updates or removes. Entries it does not find are kept: `--prune` removes those whose directories no longer exist, and `--replace` removes all of them, including repositories left out by `--filter` or `--max-depth`. `--replace` also overwrites a metafile that cannot be read. Repositories without a remote are skipped, as there is nothing to clone them from.
- `sync` clones the recorded repositories that are missing. It does not update the others; use `gitter pull` for that. `--jobs` sets parallel clone concurrency (default `4`, minimum `1`); `--no-checkout` skips checking out recorded branches. It never clones through a symbolic link or into a git directory.
- `status` compares recorded repositories with the workspace and reports missing, dirty, wrong-remote, wrong-branch, and untracked repositories. A `wrong-branch` row says what is checked out instead: `on <branch>`, `HEAD is detached`, or `no commits yet`. `--json` prints the same results as an array, with the remote or branch it found in `actual` if that is a wrong one. If there is none, `actual` is `null` and `reason` says why: `no-remote`, `detached` or `no-commits`. Every entry has the keys `path`, `url`, `branch`, `status`, `actual` and `reason`; `url` and `branch` are `null` for an untracked repository. Totals always come in the same order.
- `list` prints recorded repositories. `--json` prints them as an array. Alias: `ls`.
- `--dry-run` previews changes without writing or cloning, where supported.

`status`, `sync` and `list` follow `--filter`, so `gitter meta sync -f 'path:libs/'` clones only what belongs in `libs`. The filter checks the repository on disk. If it is not cloned yet, the filter checks its recorded path, name, URL and branch, and everything else counts as empty: `dirty:` does not match it, and `! dirty:` does. `dump` records only the repositories that match. `init`, `add` and `remove` ignore the filter.

All of them print one row per repository: what happened, its path, its recorded branch (`-` if there is none), and details such as the URL. `list` has no first column.

```text
ok            apps/web   main
wrong-branch  libs/api   main  on dev
missing       tools/cli  -
untracked     scratch
1 ok, 1 missing, 1 wrong-branch, 1 untracked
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
gitter meta list --file workspace-repos.toml
```

### Generate shell completions

```sh
gitter completion [SHELL]
```

Generates completion definitions for `bash`, `elvish`, `fish`, `powershell`, or `zsh`. If no shell is specified, `gitter` uses `$SHELL` and falls back to Bash.

```sh
gitter completion zsh > ~/.zfunc/_gitter
gitter completion bash > ~/.local/share/bash-completion/completions/gitter
gitter completion fish > ~/.config/fish/completions/gitter.fish
```

For Zsh, `~/.zfunc` must be in `fpath` before `compinit` runs in `~/.zshrc`. For the other shells, load the completions in the startup file:

| Shell | Line for the startup file |
| --- | --- |
| Elvish | `eval (gitter completion elvish \| slurp)` |
| PowerShell | `gitter completion powershell \| Out-String \| Invoke-Expression` |

### Show help

```sh
gitter help
gitter help placeholders
gitter help gitterignore
gitter help filters
gitter help completions
gitter help list
gitter help meta sync
```

`gitter help` followed by a command explains that command, as `gitter list -h` does. The help of a command leaves out the common options that make no difference to it, such as `--quiet` for `list`. The topics describe placeholders, `.gitterignore` files, filter expressions, and shell completion setup.

## Filter expressions

Use `-f`/`--filter` with one or more clauses. Combine clauses with `&&` (AND), `||` (OR), `!` (NOT), and parentheses. A single `&` or `|` works too.

```sh
gitter list -f 'name:api'
gitter list -f 'path:services+ && (branch:main || branch:release+)'
gitter list -f '!(name:test+ || name:temp+)'
```

Supported clause prefixes are `path`, `name`, `branch`, `language`, `dirty`, `bare`, `active`, `ahead`, `behind`, `stash`, `state`, `remote`, and `author`. For text values:

| Pattern | Match |
| --- | --- |
| `value` | Exact match |
| `value+` | Starts with `value` |
| `+value` | Ends with `value` |
| `+value+` | Contains `value` |

`path:` compares the directory that contains the repository, relative to the workspace and ending in `/`. A repository `services/api` matches `path:services/` or `path:services+`, and one at the top of the workspace has an empty path.

Quote a value that contains spaces or any of `( ) & | !`, and keep `+` wildcards outside the quotes:

```sh
gitter list -f 'author:"Ada Lovelace"'
gitter list -f 'author:+"van R"+'
```

`dirty:` and `bare:` test whether a repository has uncommitted changes or is bare; the text after the colon is ignored. `active:` compares the age of the last commit. Valid duration units are `y` (years), `mo` (months), `d` (days), `h` (hours), `mi` (minutes), and `s` (seconds); multiple units can be combined:

```sh
gitter list -f 'active:<7d'
gitter list -f 'active:>1y3mo'
gitter list -f 'active:2d'
```

`<duration` means newer than the duration; `>duration` means older. An unprefixed duration matches commits approximately that age (within one minute).

`ahead:`, `behind:` and `stash:` take `N`, `>N`, `<N`, or nothing (more than zero); repositories without an upstream never match `ahead` or `behind`. `state:` matches any in-progress operation, `state:rebase` a specific one. `remote:` matches the fetch URL of any remote and `author:` the latest commit author's name or email, using the text patterns above.

```sh
gitter list -f 'ahead: || stash:'
gitter list -f 'behind:>5 && !state:'
gitter list -f 'remote:+github.com+'
```

## Placeholders

Placeholders use the `{_tag_}` form and can appear in info templates, sort templates, command arguments, Bash snippets, and—when `--placeholder` is enabled—script contents. See `gitter help placeholders` for the same list on the command line. An unknown placeholder is left as it is, with a warning if it is in an info or sort template. The repository's own absolute path is `{_path:a_}{_name_}`.

In an info line, a value that the repository does not have is shown as `-`, and the branch of a repository without commits as `no commits`. Markers such as `{_dirty_}` or `{_state_}` are left out when they do not apply, together with the spaces around them. Commands, scripts and sort templates get an empty value instead, and `detached` as the branch if there is none.

| Placeholder | Value |
| --- | --- |
| `{_remote:n_}` | Remote name |
| `{_remote:f_}` | Fetch URL |
| `{_remote:p_}` | Push URL |
| `{_repo_}` | Path and name of the repository, relative to the workspace |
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
| `{_state_}` | In-progress operation (merge, rebase, cherry-pick, ...) |
| `{_shallow_}` | `shallow` for a shallow clone |
| `{_remote:c_}` | Number of remotes |
| `{_tag:c_}` | Number of tags |
| `{_worktree:c_}` | Number of linked worktrees |
| `{_stash:c_}` | Number of stash entries |
| `{_user:n_}` | Configured `user.name` |
| `{_user:e_}` | Configured `user.email` |
| `{_commit:s_}` | Latest commit summary |

### Placeholders in shell code

In `bash` snippets and `script --placeholder`, values are passed to the shell as `GITTER_PH_<n>` environment variables rather than pasted into the code, so repository content such as commit messages is not executed. Only plain numbers, such as a commit count, are pasted, so they can be used in arithmetic. Avoid feeding text values back into `eval`, a nested shell or an arithmetic expression.

`exec` does the same for the code given to a shell, as in `gitter exec sh -c 'echo {_name_}'`. The arguments of any other program, and of Git, get the plain values, so do not use a placeholder in an argument that is run as code, as in `env sh -c`, `ssh`, `python -c` or `git submodule foreach`.

A placeholder can be written bare, inside either kind of quotes, or in a heredoc. In PowerShell, a command whose path contains one needs the call operator and quotes: `& "./{_name_}/run.sh"`.

## Ignore repositories

Place a `.gitterignore` file in a workspace directory to exclude matching repositories during discovery. Patterns are relative to the directory containing that file, and match the path from there, not just the name: `legacy` does not ignore `services/legacy`.

```text
# Ignore one repository path
services/legacy

# Ignore paths beginning with this text
experimental*

# Ignore repositories below a direct child directory
generated/*

# Ignore repositories below child directories with this prefix
vendor-*/*
```

See `gitter help gitterignore` for the supported pattern forms.
