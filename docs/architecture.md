[Usage guide](README.md)

# Architecture

How the code of `gitter` is organized, for people who want to change it. For setting up and for the checks to run, see the [contributing guide](../CONTRIBUTING.md). For the rules to follow in new code, see the [code guide](code-guide.md), and to add a command, [develop a new command](new-command.md).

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
   └─ Plan::Each           git, exec, bash, script
         ▼
      execute: run_per_repo
         │                 one place that runs, for text and JSON:
         │  build          fill in {_name_} and the others for each repository
         │  run            one by one on the terminal, or captured
         │                 with --jobs, --timeout or --json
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

Not every command takes all steps:

- `git`, `exec`, `bash` and `script` differ only in the command they build. Each returns a `Plan::Each` with a closure, which returns the command as it is shown and the one to run. With `--dry-run`, the commands are shown, but nothing is run or remembered.
- `--fetch` is only for `list`, `tidy` and `meta status`. It prints a note before it starts, except with `--json`.
- `meta` gets its repositories from the metafile, and filters them with `matching` in `commands/meta/mod.rs`. Only `meta status` and `meta dump` search too. `meta status` also fetches in recorded repositories that the search does not find, for example because they are too deep.
- `run`, `completion`, `man` and `help` do not look for repositories, and neither do the other subcommands of `meta`. Their plan is `Direct`.

A repository that cannot be read does not stop the others. `find_repos` returns it separately, with the reason, and who gets it decides what to do: `list` warns, and `execute` counts it as failed.

### Where it can stop

| Status | Where | Because of |
| --- | --- | --- |
| 2 | `cli` | A mistake in the command line or in a configuration file, or an unknown saved command |
| 2 | `validate` | An invalid sort order or filter, or options of `meta` that do not go together, if clap cannot check it |
| 1 | `find_repos` | The directory cannot be opened, a `.gitterignore` file is invalid, `--failed` knows no failure, or the filter needs labels and the metafile cannot be read |
| 1 | `meta` | The metafile cannot be read or written |
| 1 | `script` | The script cannot be read |
| 1 | `run --init`, `man --write` | A file cannot be written |
| 1 | `println!` | The output cannot be written |
| The signal | `program/stop.rs` | Ctrl-C, `kill` and other signals, once all commands have ended |
| 1 | The end of a command | Something failed in a repository, or `meta status` or `run --check` found a problem |

`validate` checks what the request alone can tell, and only what the command uses. So a mistake in the command line is reported before one in a file, and before anything is done.

After the command line is read, nothing else ends the program: a command returns a `Stop`, with the message and the status, or an `Outcome`. Both are in `contract.rs`. `main.rs` prints the message and ends with the status. The exceptions are `println!`, `help`, for which clap prints and exits, and a signal. `tests/integration/layout_tests.rs` checks that no other code calls `process::exit`.

`find_repos` stops before it fetches or reads a repository, so a mistake costs no time. [Exit status](running.md#exit-status) explains it to users.

## Modules

| Directory in `src` | What it does |
| --- | --- |
| `flow.rs` | The way of a command through the program: receive the request, validate it, ask the command for its plan, and then search and run what it needs. It also remembers failures for `--failed`. `main.rs` only prepares the process, prints a `Stop` and sets the exit status. |
| `validate` | Turns a `Request` into a `Checked`, or refuses it. `mod.rs` knows what each command uses, and makes `Search`, `View` and `HowToRun` from the common options, `selection.rs` checks the filter and the sort order, and `meta.rs` options that do not go together. |
| `cli` | The names of the commands and their options, in `args`, defined with [clap](https://docs.rs/clap). `parse.rs` returns a `Request`: it reads the arguments, if needed more than once, as a saved command or the defaults for one command change them. `attached_values.rs` handles `-d1`, `mistyped.rs` the suggestions, `command.rs` hides the options that a command does not use from its help, and `unused.rs` stops if one of them is given. |
| `find` | Finds the repositories for a command, with `find_repos`, which returns a `Found`. `fetch.rs` is for `--fetch`. |
| `commands` | The commands, one file or directory for each. `plan` in `mod.rs` chooses one, and returns its `Plan`. `script` runs a file as it is with `raw.rs`, or with its placeholders filled in with `processed.rs`. `help` has the topics of `gitter help`. `completion.rs` takes the script for the Tab key from [clap_complete](https://docs.rs/clap_complete), and adds the saved commands with the code in `completion`. For their names, the script runs the hidden `gitter completion saved`. `man.rs` writes the man pages with [clap_mangen](https://docs.rs/clap_mangen). `exec/shell_code.rs` finds the code among the arguments of a shell. |
| `execute` | Runs a command in each repository, with `run_per_repo`, for `git`, `exec`, `bash` and `script`. It tells a `Show` what happens, and prints nothing itself. |
| `print` | What commands print: lines, a tree, details or JSON about repositories, and in `report.rs` the rows and totals of `tidy`, `meta` and of failures. `notes.rs` says why there is nothing to show, and `show_text.rs` and `show_json.rs` are the two kinds of `Show`, for the results of a command. |
| `config` | The configuration files, of the user and in the current directory. `files.rs` finds, reads and merges them, `defaults.rs` has the options that each command can have a default for, and `check.rs` lists all mistakes. It does not know the command line: `cli/command.rs` passes that in. [`global.toml`](../assets/config/global.toml) and [`local.toml`](../assets/config/local.toml) in `assets/config` are the ones that `gitter run --init` creates. `cli/saved.rs` turns `gitter run <NAME>` into the command line it stands for, which is then parsed like any other. `gitter run -v` shows that same line, and `cli/check.rs` looks for mistakes in it for `gitter run --check`. `cli/defaults.rs` adds the defaults for one command to the command line in the same way, except where an option was given. |
| `contract.rs` | The types that these parts exchange: `Request` and `Checked`, and what is in it: `Search` says where to look for repositories and which to take, `View` how the output looks, and `HowToRun` how to run something in each. `Plan` is what a command needs, and `Found` what the search found. `Show` is how `execute` tells `print` what happens. Also how a command ends: `Outcome` if it did its work, and `Stop` if it cannot go on. |
| `failed.rs` | Remembers where the last command failed, for `--failed`. |
| `workspace` | The repositories of a directory. `find_repo_dirs.rs` finds them, and `ignore.rs` reads `.gitterignore`, with the patterns of the [ignore](https://docs.rs/ignore) library. `Repositories` has the details of all of them, `filter` those that match, and `sort.rs` the sort orders. |
| `repository` | One repository. `Properties` has its details. It does not print them: that is in `print`. `helper` reads each detail with [git2](https://docs.rs/git2), and `units.rs` has sizes, ages and durations as text. |
| `placeholder` | The table of placeholders in `holder.rs`, and how to fill them in. `render_args.rs` does so in a list of arguments, and `shell` in shell code. |
| `program` | Starts other programs. `run_parallel.rs` runs several at once and captures their output, and `limit.rs` is the time limit of `--timeout`. `stop.rs` stops them after the limit, or if `gitter` has to end. On Unix, a signal such as the one of `kill` only wakes a thread, which asks all programs below `gitter` to end, forces those that do not, and then ends `gitter` by the same signal. `processes.rs` finds these programs. If the system does not list them, as in some sandboxes, only the commands that `gitter` itself has started are stopped, with a warning. |
| `meta` | The metafile: its format, checks, reading and writing. It is replaced in one step, with `replace.rs`. |
| `style`, `macros` | Colors, column widths, how a command line is shown, and the macros that print: `println!`, `eprintln!`, `print_error!` and `print_warn!`. |
| `crash.rs` | Turns a panic into the error of one repository. |
| `replace.rs` | Replaces a file in one step: writes a new one next to it, and renames it. For the metafile and `failed.rs`. |
| `address.rs` | Leaves out the password in the address of a remote. |

The parts depend on each other in one direction. `flow.rs` is at the top. Below it are the stages `cli`, `validate`, `commands`, `find` and `execute`, then `print`, and then `contract.rs`. The others do not use any of these. Only a unit test in `config` does, to compare the example files with the options. No stage uses another: they only meet in `flow.rs`. `cli/args` is not part of a stage, as it has only types: `validate`, `commands` and `contract.rs` use the options in it, and `find`, `execute` and `print` do not know the command line at all. Four commands may use `cli` itself, as the command line is their topic: `completion`, `help`, `man` and `run`. Below that, `workspace` uses `placeholder`, as a sort order can be a template, and `placeholder` uses `repository`, as it shows details of a repository. Never the other way round: `tests/integration/layout_tests.rs` has the order of all parts and the list of stages, and checks both.

## Things to know

### Only what is needed is read

Some details are slow to get: the size, the languages, or whether there are uncommitted changes. `Needed` is a set of flags for such groups. The templates, the filter and the command say which they use, and only those are read. The filter comes first: what it needs is read for all repositories, and the rest only for those that match. `list --long` and `list --json` read everything.

`SAME_AFTER_FETCH` next to `Needed` lists what `git fetch` does not change: remotes, the branch, uncommitted changes, languages, the user and labels. A filter that needs only these chooses where `--fetch` fetches. Anything not in the list counts as changed, so a new detail is safe without doing anything.

Up to 20 repositories are read at once, on the thread pool of Tokio. `--jobs` has nothing to do with this: it sets how many commands run at once.

If `gitter` or a library panics while it reads a repository, `or_crashed` in `crash.rs` turns that into the error of this repository, so the others go on. `meta status`, `meta sync` and `tidy` use it for their own work in a repository, too. This needs `panic = "unwind"` in `Cargo.toml`.

### Commands run directly or captured

Usually, a command gets the terminal itself, so it can use colors and ask for input. With `--jobs`, `--timeout` or `--json`, `run_parallel` captures the output, and passes it on in the order of the repositories, as soon as all before it are done.

Both ways are in `run_per_repo`, for text and for JSON. It decides what runs and what counts as failed, and returns the results. `flow.rs` remembers them for `--failed` before it prints the end, as with `| head`, printing can end the program. What it looks like is in `show_text.rs` and `show_json.rs`, which get the results through the trait `Show`.

### Values never become code

Names, branches and commit messages come from other people, so they must not end up in shell code. `placeholder/shell` replaces each placeholder in code with a reference to an environment variable, `GITTER_PH_<n>`, and follows the quotes around it. Each family of shells has its own file, because their quoting differs. Only plain numbers are pasted. `commands/exec/shell_code.rs` finds the code in `gitter exec sh -c '...'`, which is treated the same way.

Saved commands do run, so `config/files.rs` reads them only from the directory of the user and from `.gitter/config.toml` in the current directory, never from the repositories it finds. The second file can come from someone else: its commands run only with `gitter run`, and `gitter` says if one changes a command of the user. The Tab key only reads names and descriptions, and the completion scripts must treat them as plain text.

Its defaults count at once, so `refuse_unsafe_defaults` in `config/defaults.rs` refuses those that could run a program or overwrite a file. Text from a configuration file can also have control characters, which a terminal would follow: print it with `show_controls`.

Names, commit messages and addresses of a repository can have control characters too. `Properties` keeps them, as commands, filters and JSON need the real values. `Properties::shown` is a copy without them for output that people read, and is also what the columns are measured with.

An address can have a password. `without_password` in `src/address.rs` removes it. `Properties::shown` and the JSON of `list` use it, and so does `Metadata::new`, for the metafile. Commands get their arguments from the real properties, while the line after `$` is built from `Properties::without_passwords`. For a metafile that has a password already, `Metadata::shown_url` is the address for output.

A metafile can come from someone else too. `Metadata::validate` refuses paths outside the workspace, control characters, and values that Git would read as options, `CloneKind` allows only fixed words for how to clone, and `check_target` refuses to clone through a symbolic link or into a Git directory.

`tests/integration/security_tests.rs` tests these. Add to it if you change how placeholders are filled in, what is cloned, or what people see.

### Output

People see paths with `./` in front, from `shown_repo` and `shown_path`. Commands, JSON and the metafile get them without it, from `repo`.

Results go to standard output; notes, totals, warnings and errors to standard error. The exception is `show_text.rs`, which prints the line about each repository to standard output, next to the output of its command.

Text is always built with colors. `anstream` removes them when printing, for each stream on its own, if they are not wanted. So print with `crate::println!`, and measure text with `display_width`, not `len`.

## Common changes

**Add a placeholder**

1. Add a field to `Properties` in `repository/properties.rs`, and fill it in `fill`, with a function in `repository/helper`. If the column can be aligned, add its width to `PropertyLengths` in `property_lengths.rs`.
2. Add an entry to the table in `placeholder/holder.rs`. `gitter help placeholders` lists it from there.
3. If it needs work to read, add its tag to `Needed::for_tag` in `repository/needed.rs`. Without that, the value stays empty.
4. Add it to [placeholders](placeholders.md), to `tests/scripts/print_placeholders.sh`, and to `tests/integration/placeholders_tests.rs`. A test fails if the script lacks one.

**Add a filter**

1. Add it to `FilterType` in `workspace/filter/clause.rs`, and follow the compiler to where it is parsed there, and compared in `matching.rs`.
2. Name the details it reads, so that they are there when the filter runs. If `git fetch` can never change them, they may go into `SAME_AFTER_FETCH` in `needed.rs`.
3. Add it to `commands/help/print_filter_help.rs`, [filters](filters.md) and `tests/integration/filter_tests.rs`.

**Add an option**

1. Add it to the arguments in `cli/args`. The text of its doc comment is its help.
2. Common options appear in the help of every command. If yours makes no difference to some, hide it there in `command.rs`.
3. Add a common one to [options](options.md) and [saved commands](configuration.md#options), and any other to the page of its command.
4. If a command can have a default for it, add it to `COMMAND_DEFAULTS` in `config/defaults.rs` and to [defaults for one command](configuration.md#defaults-for-one-command). Leave out options that choose repositories, or that delete or overwrite something. If it could run a program or choose a file, refuse it in the local file, in `refuse_unsafe_defaults`.
