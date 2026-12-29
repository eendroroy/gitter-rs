[Usage guide](README.md)

# Commands

For a short overview, see [the list of all commands](command-list.md).

## List repositories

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
./libs/api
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

`commit`, `author` and `date` describe the latest commit, and `user` is the name and email that Git would use for a new one. Every remote has a line, with its push URL if that is another one. Addresses are shown without [passwords](metafile.md#passwords). Contributors are the authors of the commits in the current branch, told apart by email; a `.mailmap` file joins the addresses of one person. `code` counts the lines of code per language in the working tree, without empty lines, comments and ignored files. `status` also names an operation in progress, such as a merge, and says if the repository is bare or a shallow clone. A value that the repository does not have is shown as `-`. `--sort` and `--filter` work as usual, while `--info-template` and `--align` make no difference.

```sh
gitter list --tree
```

`--tree` shows the repositories below the directories that contain them:

```text
.
├─ scratch         main  8c5c2e75  2 h  Ada Lovelace
├─ apps
│  └─ web   dirty  main  1d86c6ac  3 d  Ada Lovelace
└─ libs
   └─ api          dev   f2e91f8e  4 d  Ada Lovelace
```

The first line is the workspace, with its details if it is a repository itself. Directories without a repository are left out. Each directory lists its repositories first and then its directories, both by name. With another `--sort`, they follow that order, and a directory comes where its first repository does. The tree takes the place of `{_repo_}` in `--info-template`, and is always the first column. `--tree` cannot be used with `--long` or `--json`.

```sh
gitter list --fetch --filter 'behind:'
```

```text
Fetching in 12 repositories ...
./libs/api  dev   f2e91f8e  4 d  Ada Lovelace
```

The first line says that this can take a moment. It goes to standard error, and `--json` leaves it out.

`--fetch` runs `git fetch` first, in the repositories that have a remote, so `behind:` and `{_behind_}` compare with what the remotes have now. Without it, `list` never uses the network, unless `fetch = true` is [a default](configuration.md#defaults-for-one-command) in your global configuration file. It fetches in 8 repositories at once, or as many as `--jobs` before the command says, and [`--timeout`](options.md#time-limit) works too: `gitter -j4 --timeout 30s ls --fetch`. A repository in which it fails gets a warning, and is listed as it is. Git cannot ask for a password there. With [`--failed`](options.md#run-again-where-it-failed), it fetches only where the last command failed. `gitter meta status` and [`gitter tidy`](#delete-finished-branches) have the same option.

With `--filter`, it fetches only in the repositories that match, if the filter uses nothing but `name:`, `path:`, `branch:`, `remote:`, `label:`, `dirty:`, `language:`, `worktree:` or `bare:`. Fetching can change what the others compare, such as `behind:` or `active:`, so with one of these it fetches everywhere and then checks the filter.

```sh
gitter list --json
```

`--json` prints an array with every repository property; absent values are `null`. `branch` is `null` when HEAD is detached (`detached` is `true`) or the repository has no commits (`detached` is `false`). `path` is relative to the working directory, without the `./` of the other output, and `.` for a repository that is the working directory itself. `remotes` lists every remote, `remote` only the first by name. Their addresses have no [passwords](metafile.md#passwords). `commit.time` is in the local time zone, and `commit.timestamp` has the same time in seconds since 1970. `size` is a text for people, and `size_bytes` the same as a number. `languages` lists every language with its lines of code, and `language` is the first of them. `--json` and `--long` also read all files and the whole history to count lines, commits and contributors, so they can be slower than a plain list.

## Run Git commands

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
gitter -- -C src status --short
```

This matters most for `-c` and `-C`. Without `--`, `-c` is `--show-command`, and `-C` is the workspace and not a directory in each repository, also after `gitter git`.

## Run an arbitrary program

`exec` runs a program in each repository. The alias is `e`. Placeholders may be used in the program arguments. Everything after the program name goes to the program, including flags that `gitter` also has: `gitter exec head -n 5 README.md`.

```sh
gitter exec cargo test
gitter e echo '{_name_} is in {_path:a_}'
gitter exec --filter 'name:service+' cargo test --workspace
```

## Evaluate a Bash snippet

`bash` evaluates a command string using `bash -c` in each repository. The alias is `b`. Use `script` for larger scripts or other shells. Write options of `gitter` before the code, as everything after its first word belongs to it.

```sh
gitter bash 'git status --short'
gitter b 'printf "%s\n" "{_name_}"'
gitter bash 'git status --short | head -5'
```

## Run a script file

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

## Save commands

Commands that you use often can have a name. Save them in your [configuration file](configuration.md), `~/.config/gitter/config.toml`, or for one workspace in `.gitter/config.toml`:

```toml
[commands.update]
about = "Pull everything that is clean and behind"
filter = "behind: && !dirty:"
jobs = 8
run = ["git", "pull", "--ff-only"]
```

```toml
[commands.todo]
plain = true
run = ["bash", "git grep -n TODO | head -5"]
```

```sh
gitter run update
gitter run update --dry-run
gitter -f 'name:api' run update
gitter run update -- --rebase
gitter run                  # list them
gitter run -v               # list them, with the full commands
gitter run update -v -n     # show the full command, and what it would run
gitter run --init           # create the global file
gitter run --init --local   # create one for this directory
gitter run --check          # look for mistakes in both files
```

`gitter run` without a name lists them, with the text of `about`, and marks those from the local file. `--init` [creates a file](configuration.md#create-them) to start with, and never overwrites one. These are the samples that it writes: [global](../assets/config/global.toml) and [local](../assets/config/local.toml).

`run` is what you would write after `gitter`, with each argument on its own: `["exec", "cargo", "test"]` for a program, `["bash", "..."]` for shell code, or `["list", "--tree"]`. It must start with a command of `gitter`, such as `git`. No shell takes the list apart, and placeholders work as usual.

The other settings are [common options](options.md) by their long names, such as `max-depth = 4` or `reverse = true`. The [configuration file](configuration.md#saved-commands) has all of them.

`-v` or `--verbose` shows the full `gitter` command that a saved one stands for, with everything from both files and the command line. You can copy it:

```text
update  Pull everything that is clean and behind
        $ gitter --filter='behind: && !dirty:' --jobs=8 git pull --ff-only
```

With a name, the command also runs, unless you add `--dry-run`. The line then goes to standard error. [Defaults](configuration.md#defaults) are not in it, as they apply to other commands too.

An option on the command line wins over the saved one, before `run` or after the name. If both have a filter, only repositories that match both are used. Arguments after `--` go to the end of the command.

## Delete finished branches

`tidy` finds local branches that were merged and can go. It only shows them, unless you add `--delete`:

```sh
gitter tidy
gitter tidy --delete
```

```text
delete  ./apps/web  fix/login    1d86c6ac52f0  merged into origin/main
keep    ./libs/api  feature/old  f2e91f8e0c5b  upstream is gone, 2 commits not merged
1 to delete, 1 to keep (dry run, nothing changed)
```

- `delete`: all commits of the branch are in the default branch of its remote, such as `origin/main`. This also finds a branch that still exists on the remote, or that has no commits of its own yet. To get a deleted branch back, use the commit that is shown: `git branch fix/login 1d86c6ac52f0`.
- `keep`: the branch was deleted on the remote, but some of its commits are not in the default branch. That can be a squash merge, or work that exists nowhere else. Git cannot tell them apart, so `tidy` never deletes these. Check them, and delete them with `git branch -D`.
- `skip`: Git does not know the default branch of the remote. `git remote set-head origin --auto` in that repository asks the remote for it.

`tidy` never touches the default branch, or a branch that a working tree is on, also a [linked one](https://git-scm.com/docs/git-worktree). Repositories without a remote are left alone, and nothing changes on the remote.

It compares with what was fetched last. `gitter tidy --fetch` fetches first, as with [`list`](#list-repositories). To always do that, set `fetch = true` below [`[defaults.tidy]`](configuration.md#defaults-for-one-command) in your global configuration file. To notice branches that were deleted on the remote, run `gitter fetch --prune`.

## Get the results as JSON

With `--json`, `git`, `exec`, `bash` and `script` print one array instead of text, once all commands have ended:

```sh
gitter --json rev-parse HEAD
gitter exec --json cargo test
```

```json
[
  {
    "command": "git rev-parse HEAD",
    "error": null,
    "path": "libs/api",
    "status": 0,
    "stderr": "",
    "stdout": "f2e91f8e0c5b7f3f0a9d1c1b2a3948576a6b7c8d\n"
  }
]
```

There is an entry for each repository, in the usual order. `path` is the one of `list --json`. `command` has no [passwords](metafile.md#passwords) from addresses that placeholders filled in. `status` is the exit status. It is `null` if there is none, and `error` then says why: `not started: …`, `signal 9 (SIGKILL)`, or `skipped` after a failure with `--fail-fast`. With `--dry-run`, both are `null`. With `--quiet`, `stdout` is `null`. Bytes that are not UTF-8 are replaced by `\ufffd`.

A repository that `gitter` [cannot open](options.md#exit-status) has its entry at the end. `error` has the reason, also with `--dry-run`, and everything else but `path` is `null`.

Nothing else is printed to standard output, but `gitter` still exits with status 1 if a command failed. As with `--jobs`, commands get no input. `--info-template`, `--align`, `--show-info` and `--show-command` cannot be used with it.

## Generate shell completions

```sh
gitter completion [SHELL]
```

Generates completion definitions for `bash`, `elvish`, `fish`, `powershell`, or `zsh`. If no shell is specified, `gitter` uses `$SHELL` and falls back to Bash.

Add the line to the startup file of your shell, and open a new terminal:

| Shell | Startup file | Line |
| --- | --- | --- |
| Bash | `~/.bashrc` | `eval "$(gitter completion bash)"` |
| Zsh | `~/.zshrc`, after the line with `compinit` | `eval "$(gitter completion zsh)"` |
| Fish | `~/.config/fish/config.fish` | `gitter completion fish \| source` |
| Elvish | `~/.config/elvish/rc.elv` | `eval (gitter completion elvish \| slurp)` |
| PowerShell | the one that `$PROFILE` names | `gitter completion powershell \| Out-String \| Invoke-Expression` |

For Bash, Zsh and Fish, you can use a file instead. The terminal then starts a little faster, but you have to create the file again after each update of `gitter`:

```sh
gitter completion bash > ~/.local/share/bash-completion/completions/gitter
gitter completion zsh > ~/.zfunc/_gitter
gitter completion fish > ~/.config/fish/completions/gitter.fish
```

Create the directory first if it does not exist. Bash needs the package `bash-completion` for this, and Zsh the line `fpath+=(~/.zfunc)` in `~/.zshrc`, before the one with `compinit`.

After `gitter run`, the Tab key also offers your [saved commands](#save-commands), for the directory you are in. Zsh, Fish, Elvish and PowerShell show what each of them does. In Elvish and PowerShell, this works if no options come before `run`.

## Generate man pages

```sh
gitter man [--write <DIRECTORY>]
```

Prints the man page of `gitter`. With `--write`, it writes this page and one for each command to the directory instead, which is created if it does not exist. `--write` needs a version of `gitter` after 0.6.1.

| Option | Meaning |
| --- | --- |
| `--write <DIRECTORY>` | Write the pages of all commands to this directory. If it has pages that differ, `gitter` lists them, writes nothing, and exits with status 1 |
| `--force` | Replace pages that differ, such as those of an older version |
| `-n`, `--dry-run` | Show what would be written, without writing it |

```sh
gitter man --write ~/.local/share/man/man1
man gitter
man gitter-meta-sync
```

The name of a page is the command with hyphens: `gitter-list` for `gitter list`, and `gitter-meta-sync` for `gitter meta sync`. Aliases such as `ls` have no page. Nor do the topics of [`gitter help`](#show-help), such as `filters`.

If `man` does not find them, add the line `export MANPATH="$HOME/.local/share/man:"` to the startup file of your shell. The colon at the end keeps the other man pages. After an update of `gitter`, run the command again with `--force`. The pages show the defaults of `gitter`, not those in your [configuration file](configuration.md).

To only have a look, write them to another directory. Its last part must be `man1`, where `man` looks for commands:

```sh
gitter man --write /tmp/gitter-man/man1
MANPATH=/tmp/gitter-man man gitter-list
```

## Show help

```sh
gitter help
gitter help placeholders
gitter help gitterignore
gitter help filters
gitter help completions
gitter help config
gitter help list
gitter help meta sync
```

`gitter help` followed by a command explains that command, as `gitter list --help` does. `-h` prints a shorter version, with one line for most options. The help of a command leaves out the common options that it does not accept, such as `--quiet` for `list`. No other word can follow a topic. The topics describe placeholders, `.gitterignore` files, filter expressions, shell completion setup, and the configuration file.
