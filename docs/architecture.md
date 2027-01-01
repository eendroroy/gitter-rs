[Usage guide](README.md)

# Architecture

How the code of `gitter` is organized, and where new code belongs. The [code guide](code-guide.md) has the rules for writing it, [extend gitter](extending.md) the steps to add something, and [contributing](../CONTRIBUTING.md) the setup and the checks.

## From the command line to the output

```text
command line
   ▼
cli                        read the configuration files and the command line,
   │                       put in a saved command and the defaults,
   │                       refuse options that the command does not use,
   │                       and without a command, take the arguments for git
   ▼
validate                   check the sort order, the filter and combinations of options,
   │                       and split the common options into Search, View and HowToRun
   ▼
commands: plan             the command says what it needs, as one of three plans:
   │                       read a script or the metafile, if it decides what to search for
   ├─ Plan::Direct         no search: the command does its work. The end
   ▼
find: find_repos           for the other two plans, one search, in this order:
   │  search               follow .gitterignore, warn about what cannot be opened
   │  --failed             keep only those in which the last command failed
   │  labels               from the metafile, if they are needed
   │  --fetch              here, if fetching can change what the filter reads
   │  filter               read what it needs, and keep those that match
   │  --fetch              or else here, only in those that match
   │  read the rest        only what the command and the templates use
   │  sort, measure        the widths of the columns
   ▼
   ├─ Plan::Search         the command goes on with what was found:
   │                       list prints lines, a tree, details or JSON
   │                       tidy, meta status and meta dump print rows and totals
   └─ Plan::Each           git, exec, script
         ▼
      execute: run_per_repo
         │                 one place that runs, for text and JSON:
         │  build          fill in {_name_} and the others for each repository
         │  run            one by one on the terminal, or captured
         │                 with --jobs, --timeout, --group, --hide-empty or --json
         │  show           show_text: each result as soon as it is its turn
         ▼
      flow: remember       where it failed, for --failed
         ▼
      print: end           show_text: list the failures
         │                 show_json: one array with all results
         ▼
      exit status          1 if a command failed or a repository cannot be read
```

`flow.rs` is the only place that calls these parts, and none of them calls another. A command never searches or runs something in each repository by itself: it returns a `Plan`, and the flow does the rest.

- `git`, `exec` and `script` differ only in the command they build. With `--dry-run`, the commands are shown, but nothing is run or remembered.
- `meta` gets its repositories from the metafile, and filters them with `matching` in `commands/meta/mod.rs`. Only `meta status` and `meta dump` search too. `meta status` also fetches in recorded repositories that the search does not find, for example because they are too deep.
- `run`, `completion`, `man`, `help` and the other subcommands of `meta` have the plan `Direct`.
- A repository that cannot be read does not stop the others. `find_repos` returns it separately, with the reason, and who gets it decides what to do: `list` warns, and `execute` counts it as failed.

### Where it can stop

| Status | Where | Because of |
| --- | --- | --- |
| 2 | `cli` | A mistake in the command line or in a configuration file, or an unknown saved command |
| 2 | `validate` | An invalid sort order or filter, or options of `meta` that do not go together, if clap cannot check it |
| 1 | `find_repos` | The directory cannot be opened, a `.gitterignore` file is invalid, `--failed` knows no failure, or the filter needs labels and the metafile cannot be read. All before anything is fetched or read |
| 1 | A command | It cannot read or write a file, such as the metafile or a script |
| 1 | The end of a command | Something failed in a repository, or `meta status` or `run --check` found a problem |
| 1 | `println!` | The output cannot be written |
| The signal | `program/stop.rs` | Ctrl-C, `kill` and other signals, once all commands have ended |

`validate` checks what the request alone can tell, and only what the command uses. So a mistake in the command line is reported before one in a file, and before anything is done.

After that, a command returns a `Stop`, with the message and the status, or an `Outcome`. `main.rs` prints the message and ends with the status. Nothing else ends the program, except `println!`, `help`, for which clap prints and exits, and a signal.

## Modules

Where to look for something, and where new code belongs:

| In `src` | What it has |
| --- | --- |
| `flow.rs` | The order of the steps above, but nothing about a single command. Also remembers failures for `--failed` |
| `cli` | Reads the command line, with [clap](https://docs.rs/clap). `args` has the names of the commands and their options. `parse.rs` returns a `Request`, and reads the arguments again if a saved command (`saved.rs`) or the defaults for one command (`defaults.rs`) change them. `command.rs` hides the options that a command does not use, and `unused.rs` refuses them. `mistyped.rs` has the suggestions, `attached_values.rs` handles `-d1`, `compat.rs` has a table of deprecated commands, and rewrites them to the current ones before they are parsed, and `check.rs` looks into saved commands for `run --check` |
| `validate` | Turns a `Request` into a `Checked`, or refuses it: mistakes that the command line alone shows, if clap cannot check them |
| `find` | Finds the repositories for a command, with `find_repos`, which returns a `Found`. `fetch.rs` is for `--fetch` |
| `commands` | What each command does, in a file or directory of its own. `plan` in `mod.rs` chooses one |
| `execute` | Runs a command in each repository, with `run_per_repo`. It tells a `Show` what happens, and prints nothing itself |
| `print` | What commands print: lines, a tree, details or JSON about repositories. `report.rs` has rows with a state and totals, `notes.rs` notes and warnings that several commands use, and `show_text.rs`, `show_groups.rs` and `show_json.rs` the three kinds of `Show`. `progress.rs` has the progress bar with its text |
| `contract.rs` | The types that these parts exchange, such as `Request`, `Search`, `View`, `HowToRun`, `Plan` and `Found`, and how a command ends: `Outcome` and `Stop` |
| `config` | The configuration files: `files.rs` finds, reads and merges them, `defaults.rs` has the options that each command can have a default for, and `check.rs` lists all mistakes. `[display]` is about the terminal, and no default of an option. `gitter run --init` creates the files in `assets/config` |
| `failed.rs` | Remembers where the last command failed |
| `workspace` | The repositories of a directory: finding them, `.gitterignore` with the [ignore](https://docs.rs/ignore) library, the filter and the sort order |
| `placeholder` | The table of placeholders in `holder.rs`, and how to fill them in: `render_args.rs` in a list of arguments, `shell` in shell code |
| `repository` | Facts about one repository, without printing them. `Properties` has its details, and `helper` reads each with [git2](https://docs.rs/git2). `shown.rs` has them as people see them. Longer questions have a file, such as `finished.rs` for `tidy`. `units.rs` has sizes, ages and durations as text |
| `program` | Starts and stops other programs. `run_parallel.rs` runs several at once and captures their output, `limit.rs` is for `--timeout`, `stop.rs` stops programs after it or on a signal, and `processes.rs` finds what they have started |
| `status_line.rs` | The line at the bottom of the terminal that disappears again. The macros that print, and `program` when it stops, clear it |
| `meta` | The metafile: format, checks, reading and writing |
| `style`, `macros` | Colors, widths and the look of messages, and the macros that print |
| `crash.rs` | Turns a panic into the error of one repository |
| `replace.rs` | Replaces a file in one step: writes a new one next to it, and renames it |
| `address.rs` | What the address of a remote says: `without_password` leaves out the password, and `web_page` guesses the page that belongs to it |

If you are not sure between a command and `repository`, ask if the code would still make sense without a command line. `finished_branches` in `repository/finished.rs` finds the branches that can go. `commands/tidy.rs` decides what to print, what to delete and which outcome that is.

### Who may use whom

**Dependencies point one way.** `flow.rs` is at the top. Below it are the stages `cli`, `validate`, `commands`, `find` and `execute`, then `print`, and then `contract.rs`. The others use none of these: pass in what they need as plain values.

- No stage uses another. All that `validate`, `commands` and `contract.rs` may use of `cli` are the types in `cli/args`. `find`, `execute` and `print` do not know the command line at all.
- `completion`, `help`, `man` and `run` may use more of `cli`, as the command line is their topic.
- `workspace` uses `placeholder`, as a sort order can be a template, and `placeholder` uses `repository`. Never the other way round.

`tests/integration/layout_tests.rs` has the order of all parts, and fails if one uses another above it, or if something ends the program that may not. Add a new module there.

## Things to know

### Only what is needed is read

Some details are slow to get: the size, the languages, or whether there are uncommitted changes. `Needed` is a set of flags for such groups. The templates, the filter and the command say which they use, and only those are read. The filter comes first: what it needs is read for all repositories, and the rest only for those that match. `list --long` and `list --json` read everything.

`SAME_AFTER_FETCH` next to `Needed` lists what `git fetch` does not change: remotes, the branch, uncommitted changes, languages, the user and labels. A filter that needs only these chooses where `--fetch` fetches. Anything not in the list counts as changed, so a new detail is safe without doing anything.

Up to 20 repositories are read at once. `--jobs` has nothing to do with this: it sets how many commands run at once.

If `gitter` or a library panics while it reads a repository, `or_crashed` in `crash.rs` turns that into the error of this repository, so the others go on. `meta status`, `meta sync` and `tidy` use it for their own work in a repository, too. This needs `panic = "unwind"` in `Cargo.toml`.

### Commands run directly or captured

Usually, a command gets the terminal itself, so it can use colors and ask for input. With `--jobs`, `--timeout`, `--group`, `--hide-empty` or `--json`, `run_parallel` captures the output, and passes it on in the order of the repositories, as soon as all before it are done. `--json` and `--group` print only at the end.

Both ways are in `run_per_repo`, for each kind of `Show`. It decides what runs and what counts as failed. What that looks like is in `show_text.rs`, `show_groups.rs` and `show_json.rs`. `flow.rs` remembers the failures before it prints the end, as with `| head`, printing can end the program.

### Everything ends before gitter

On Unix, a signal such as the one of `kill` only wakes a thread in `program/stop.rs`. It asks all programs below `gitter` to end, forces those that do not, and then ends `gitter` by the same signal. If the system does not list the programs, as in some sandboxes, only the commands that `gitter` itself has started are stopped, with a warning.

### Saved commands and the Tab key

`cli/saved.rs` turns `gitter run <NAME>` into the command line it stands for, which is then parsed like any other. `gitter run -v` shows that same line. `cli/defaults.rs` adds the defaults for one command in the same way, except where an option was given.

`commands/completion.rs` takes the script for the Tab key from [clap_complete](https://docs.rs/clap_complete), and adds the code in `commands/completion` for the saved commands. It gets their names from the hidden `gitter completion saved`. `man.rs` writes the man pages with [clap_mangen](https://docs.rs/clap_mangen).

### Values never become code

Names, branches and commit messages come from other people, so they must not end up in shell code. `placeholder/shell` replaces each placeholder in code with a reference to an environment variable, `GITTER_PH_<n>`, and follows the quotes around it. Each family of shells has its own file, because their quoting differs. Only plain numbers are pasted. `commands/exec/shell_code.rs` finds the code in `gitter exec sh -c '...'`, which is treated the same way.

### Files from other people

- **Configuration:** `config/files.rs` reads only the file of the user and `.gitter/config.toml` in the current directory, never one in the repositories it finds. The second can come from someone else. Its commands run only with `gitter run`, and `refuse_unsafe_defaults` in `config/defaults.rs` refuses defaults that could run a program or overwrite a file. The completion scripts must treat names and descriptions of saved commands as plain text.
- **Metafile:** `Metadata::validate` refuses paths outside the workspace, control characters, and values that Git would read as options. `CloneKind` allows only fixed words for how to clone, and `check_target` refuses to clone through a symbolic link or into a Git directory.

### Real values and shown values

Names, commit messages and addresses can have control characters, which a terminal would follow, and an address can have a password. `Properties` keeps both, as commands and filters need the real values, and JSON the control characters. For everything else, there are copies:

| Use | For |
| --- | --- |
| `Properties::shown` | Output that people read, and the widths of its columns |
| `Properties::without_passwords` | The command after `$` |
| `without_password` in `address.rs` | A single address, as in the JSON of `list` and in the metafile |
| `Metadata::shown_url` | An address from a metafile, which can have a password already |
| `show_controls` | Any other text from a file or a repository |

`tests/integration/security_tests.rs` tests all of this.

### Output

People see paths with `./` in front, from `shown_repo` and `shown_path`. Commands, JSON and the metafile get them without it, from `repo`.

Results go to standard output; notes, totals, warnings and errors to standard error. The exception is `show_text.rs`, which prints the line about each repository to standard output, next to the output of its command.

Text is always built with colors. `anstream` removes them when printing, for each stream on its own, if they are not wanted.
