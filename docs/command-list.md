[Usage guide](README.md)

# All commands

A command that can change something has `--dry-run`, or changes nothing until you ask it to. Commands that you run in your repositories can change whatever they want.

| Command | What it does | What it changes |
| --- | --- | --- |
| [`gitter list`](commands.md#list-repositories), `ls`, `l` | Lists the repositories, one on each line | Nothing |
| `gitter list --long` | Shows all details of each repository | Nothing |
| `gitter list --tree` | Shows the repositories as a tree of directories | Nothing |
| `gitter list --json` | Prints the details as JSON | Nothing |
| [`gitter git <ARGS>`](commands.md#run-git-commands), `g` | Runs a Git command in each repository | What the command changes |
| `gitter <ARGS>`, `gitter -- <ARGS>` | The same, without the word `git` | What the command changes |
| [`gitter exec <PROGRAM> [ARGS]`](commands.md#run-an-arbitrary-program), `e` | Runs a program in each repository | What the program changes |
| [`gitter bash <CODE>`](commands.md#evaluate-a-bash-snippet), `b` | Runs a line of Bash code in each repository | What the code changes |
| [`gitter script <PATH> [-- ARGS]`](commands.md#run-a-script-file), `s` | Runs a script file in each repository | What the script changes |
| [`gitter run`](commands.md#save-commands) | Lists your saved commands | Nothing |
| `gitter run <NAME> [-- ARGS]` | Runs a saved command | What the command changes |
| `gitter run --init` | Creates your global configuration file | That file, if it does not exist |
| `gitter run --init --local` | Creates a configuration file for the current directory | That file, if it does not exist |
| `gitter run --check` | Looks for mistakes in the configuration files | Nothing |
| [`gitter tidy`](commands.md#delete-finished-branches) | Shows branches that are merged and can go | Nothing |
| `gitter tidy --delete` | Deletes these branches | Local branches |
| [`gitter meta`](metafile.md), `gitter meta status` | Compares the metafile with the repositories on disk | Nothing |
| `gitter meta list`, `ls` | Lists the repositories in the metafile | Nothing |
| `gitter meta init` | Creates an empty metafile. `--force` overwrites one | The metafile |
| `gitter meta add <URL>` | Records a repository. `--clone` also clones it | The metafile |
| [`gitter meta add -`](metafile.md#add-many-repositories) | Records many repositories, from a list on standard input | The metafile |
| `gitter meta remove <REPO>...`, `rm` | Forgets repositories, but leaves them on disk | The metafile |
| [`gitter meta label <LABELS> [REPO]...`](metafile.md#labels) | Gives repositories a label, for the filter `label:` | The metafile |
| `gitter meta unlabel <LABELS> [REPO]...` | Takes a label away | The metafile |
| `gitter meta dump` | Records the repositories that are on disk. `--prune` and `--replace` also remove entries | The metafile |
| `gitter meta sync` | Clones the recorded repositories that are missing | The workspace |
| [`gitter completion [SHELL]`](commands.md#generate-shell-completions) | Prints the completions for a shell | Nothing |
| [`gitter man`](commands.md#generate-man-pages) | Prints the man page of `gitter` | Nothing |
| `gitter man --write <DIRECTORY>` | Writes the man pages of all commands. `--force` replaces those that differ | That directory |
| [`gitter help [COMMAND]`](commands.md#show-help) | Explains `gitter` or a command, as `--help` does | Nothing |
| `gitter help <TOPIC>` | Explains `placeholders`, `filters`, `gitterignore`, `completions` or `config` | Nothing |

`--fetch` with `list`, `tidy`, `meta` and `meta status` runs `git fetch` first, with a `--filter` such as `name:api` only in the repositories that match. For the options that many commands share, such as `--filter`, see [the options](options.md).
