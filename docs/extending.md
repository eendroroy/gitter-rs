[Usage guide](README.md)

# Extend gitter

The steps to add something to `gitter`. [Architecture](architecture.md) shows how the parts work together, and the [code guide](code-guide.md) has the rules.

- [Add a command](#add-a-command)
- [Add a subcommand](#add-a-subcommand)
- [Replace or rename a command](#replace-or-rename-a-command)
- [Add an option](#add-an-option)
- [Add a placeholder](#add-a-placeholder)
- [Add a filter](#add-a-filter)

## Add a command

The example is `gitter remotes`, which shows the remote of each repository. It is not part of `gitter`, but its code works as it is here.

### 1. Decide what it is

**Is it a new command?** `gitter pull` already runs any Git command, and `gitter exec` any program. A combination of these can be a [saved command](configuration.md#saved-commands). If it does a little more than an existing command, prefer an option there. If it is about the metafile, it is a [subcommand of `meta`](#add-a-subcommand).

**What is it called?** One short word that is not a Git command, as it would hide that one. See [names](code-guide.md#names).

**Which plan does it need?** A command does not search or run anything in the repositories by itself. It returns a `Plan`, and `flow.rs` does the rest:

| What the command does | Plan | Copy from |
| --- | --- | --- |
| Runs one program in each repository | `Plan::each` | `commands/git.rs` |
| Shows or changes something in the repositories that are found | `Plan::search` | `commands/tidy.rs`, or the example here |
| Does not look for repositories | `Plan::direct` | `commands/completion.rs`, `commands/man.rs` |

`gitter remotes` shows something for each repository, so it is a `Plan::search`.

### 2. Decide where the logic goes

A command file is short. It says **what it needs**, **decides** what the facts mean, and **chooses** the rows and the outcome. For everything else, go through these questions in this order. The first "yes" decides:

| Question | It goes into | In the example |
| --- | --- | --- |
| Can it be written on the command line? | `cli/args`, which has only types | `--missing` |
| Can the arguments alone show that it is wrong? | clap in `cli/args`, or else `validate`, which reads no files | The filter, which `validate` checks for all commands |
| Does it choose, filter or sort repositories? | Nothing to write: `find` does it | |
| Does it run a program in each repository, or handle `--jobs`, `--timeout` or failures of it? | Nothing to write: `execute` does it for `Plan::each` | |
| Is it a fact about one repository? | `repository`, which returns it and does not print. So it can be rows, JSON or a filter | The remotes, which `Properties` already has |
| Is it how output looks, and could another command use it? | `print` | `Report`, `Columns`, `note_if_none` |
| Is it about something else than this command, such as a file format, a placeholder or a color? | The [module](architecture.md#modules) for that | |
| Is it none of these? | `commands/<command>.rs` | Which rows there are, and that a missing remote is a problem |

`gitter tidy` is a good model. `repository/finished.rs` finds out which branches are merged. `commands/tidy.rs` decides that these are rows `delete`, and deletes them.

### 3. Add the options and the name

Create `src/cli/args/remotes_args.rs`. The comments with `///` are the text of `--help` and of the man page:

```rust
use clap::Args;

#[derive(Args, Debug)]
pub struct RemotesArgs {
    /// Only the repositories that have no remote
    #[arg(long)]
    pub missing: bool,
}
```

In `src/cli/args/mod.rs`, list the file and offer its type:

```rust
mod remotes_args;
pub use remotes_args::RemotesArgs;
```

In the same file, add the name to `GitterCommand`:

```rust
    /// Show the remote of each repository
    Remotes(RemotesArgs),
```

- Options such as `--filter`, `--sort` and `--pwd` are there already. Do not add your own for these.
- If the command deletes or overwrites something, it only shows it by default, and needs an option to do it.
- For a `Plan::each`, add `#[command(flatten)] pub how: HowArgs`, as `ExecArgs` does. This gives it `--dry-run`, `--jobs`, `--timeout`, `--json` and others after its name.
- [Add an option](#add-an-option) has more, such as checks by clap and values for the Tab key.

**Check:** `cargo build` now fails twice, in `validate/mod.rs` and in `commands/mod.rs`. These are the next steps.

### 4. Say what to validate

Add the command to the `match` in `check` in `src/validate/mod.rs`, next to those that need the same:

| The command | Goes to |
| --- | --- |
| Looks for repositories | `searched`, which checks the filter and the sort order |
| Takes them from the metafile | `recorded`, which checks only the filter |
| Needs neither | `Selection::default()` |

`gitter remotes` looks for repositories:

```rust
        | GitterCommand::Remotes(_)
```

If options do not go together and clap cannot say so with `conflicts_with` or `requires`, add a function that returns `Stop::refused`, as `check_add` in `validate/meta.rs` does.

### 5. Write the command

Create `src/commands/remotes.rs`, with one public function that has the name of the command:

```rust
use crate::address::without_password;
use crate::cli::args::RemotesArgs;
use crate::contract::{Found, Outcome, Plan, Search, View};
use crate::print::{Columns, Mark, Report, note_if_none, warn_all_undecided};
use crate::repository::needed::Needed;

pub fn remotes<'a>(search: Search, view: &'a View, args: &'a RemotesArgs) -> Plan<'a> {
    let search = Search {
        needed: Needed::REMOTE,
        ..search
    };
    Plan::search(search, move |found| Ok(show_remotes(&found, view, args)))
}

fn show_remotes(Found { search, repos, .. }: &Found, view: &View, args: &RemotesArgs) -> Outcome {
    warn_all_undecided(repos);
    note_if_none(search, repos);
    if repos.props.is_empty() && repos.unreadable.is_empty() {
        return Outcome::Good;
    }

    let mut rows = Vec::new();
    for props in &repos.props {
        match props.remotes.first() {
            None => rows.push((Mark::Missing, props.shown_repo(), "no remote".to_string())),
            Some(_) if args.missing => {}
            Some(remote) => {
                rows.push((Mark::Ok, props.shown_repo(), without_password(&remote.fetch_url)));
            }
        }
    }
    for failure in &repos.unreadable {
        rows.push((Mark::Failed, failure.props.shown_repo(), failure.reason.clone()));
    }

    let columns = Columns::new(view, rows.iter().map(|(_, path, _)| (path.as_str(), "")));
    let marks = [Mark::Ok, Mark::Missing, Mark::Failed];
    let mut report = Report::new(view, columns, &marks, false);
    for (mark, path, note) in &rows {
        report.path(*mark, path, note);
    }
    report.summary("All repositories have a remote.");
    Outcome::of(report.has_problems())
}
```

It has two parts, which run at different times:

| Part | When | What it does |
| --- | --- | --- |
| `remotes` | Before the search | Adds to the `Search` what the command needs, and returns the plan. Changes and prints nothing |
| `show_remotes` | After it, with what was found | The work of the command |

The second part always goes in this order:

1. `warn_all_undecided` names the repositories for which the filter cannot be checked.
2. With `--json`, print and return here, without notes or totals.
3. `note_if_none` says why there is nothing.
4. Do the work. A problem in one repository is a row with `Mark::Failed`, and the others go on. So are those that cannot be opened, in `repos.unreadable`.
5. Print the rows, and then the totals with `summary`.
6. Return the outcome: status 1 if there was a problem.

Some more to know:

- **`needed`** has only the details that you use, as some are slow to read. Those for the filter and the sort order are added for you.
- **To read something before the search**, such as a file that decides what to search for, do it in the first part, and return `Result<Plan, Stop>`. `Stop::failed` ends it with a message and status 1. `script` does this.
- **For your own work in a repository**, use `or_crashed`, as `tidy` does, so that a crash in one does not stop the others.
- **For `Plan::each`**, the closure returns the command as it is shown and the one to run, for one repository. Printing, `--dry-run`, `--jobs` and the outcome are not your concern. Build the shown one from `status.without_passwords()`, as `commands/git.rs` does. Arguments must stay a list, as joining and splitting breaks those with spaces.
- **For `Plan::direct`**, the function does all the work, and returns the outcome. If it must also work with a mistake in the configuration file, use `command_without_config`, as `completion` does.
- **The arguments** of the function are only what it needs of `search`, `view` and `args`, in this order. The plan borrows `view` and `args`, so nothing has to be cloned.
- **Before work that can take long** without any output, print a note to standard error, but not with `--json`.

### 6. Connect it

In `src/commands/mod.rs`, list the file and import its function:

```rust
mod remotes;
use remotes::remotes;
```

Then add it to the `match` in `plan`, in the same file:

```rust
        GitterCommand::Remotes(args) => remotes(search, view, args),
```

`src/flow.rs` stays as it is: it knows plans, not commands.

**Check:** `cargo run -- remotes` works, and prints for example:

```text
missing  ./one  no remote
ok       ./two  https://example.com/two.git
1 ok, 1 missing
```

### 7. Register it

The compiler does not remind you of these. Each command needs the first two:

| File in `src` | What to add |
| --- | --- |
| `cli/args/help_args.rs` | The command in `HelpTopic`, for `gitter help remotes` |
| `cli/command.rs` | `hide` for the common options that it does not use. This also refuses them. In the example, these are `OUTPUT` |
| `config/defaults.rs` | Its options in `COMMAND_DEFAULTS`, if some may have a default in the configuration file. In the example, `max-depth`, `sort`, `reverse` and `align`. The number in the type of the list grows by one |

In the example, these are:

```rust
    /// The command `remotes`
    Remotes,
```

```rust
    hide(&mut root, &["remotes"], &[&OUTPUT]);
```

```rust
    ("remotes", &["max-depth", "sort", "reverse", "align"]),
```

Some commands need more:

| If the command | Then add it in |
| --- | --- |
| Is a `Plan::each` | `cli/unused.rs`: in `merge_how` next to `Exec`, and in the list of commands with `--json` in `reject_unused`. In `COMMAND_DEFAULTS`, it gets `RUN_DEFAULTS` |
| Has its own `--json` or `--dry-run` | `cli/unused.rs`, in `merge_how`, so that they also work before its name |
| Has `--fetch` | `cli/unused.rs`, in `merge_how`, and `cli/defaults.rs`, in `FETCHING` |
| Does not look for repositories | `cli/parse.rs`, in `Given::read`, if it must work with a mistake in the configuration file, and `cli/saved.rs`, in `NOT_SAVED`, if it makes no sense to save it |

**Check:** `cargo run -- help remotes` shows only options that the command uses, and `cargo run -- remotes --quiet` is refused with status 2.

### 8. Test it

Create `tests/integration/remotes_tests.rs`. Tests run the real program in repositories of their own:

```rust
use crate::support::{git, gitter_command, init, outcome, temp_dir};

#[test]
fn remotes_reports_repositories_without_one() {
    let root = temp_dir("remotes-missing");
    init(&root.join("one"));
    init(&root.join("two"));
    let url = "https://user:secret@example.com/two.git";
    git(&root.join("two"), &["remote", "add", "origin", url]);
    let remotes = |args: &[&str]| outcome(gitter_command(&root).arg("remotes").args(args));

    let (status, out, err) = remotes(&[]);
    assert_eq!(status, 1);
    // Without the password.
    assert_eq!(out, "missing  ./one  no remote\nok       ./two  https://example.com/two.git\n");
    assert_eq!(err, "1 ok, 1 missing\n");

    let (status, out, _) = remotes(&["--missing"]);
    assert_eq!((status, out.as_str()), (1, "missing  ./one  no remote\n"));

    // An option that it does not use.
    assert_eq!(remotes(&["--quiet"]).0, 2);
}
```

List the file in `tests/main.rs`, and add the command to the lists in these files, all in `tests/integration`:

| File | List | If you forget it |
| --- | --- | --- |
| `completion_tests.rs` | What the Tab key offers after `gitter help`, in the order of `HelpTopic` | The test fails, once the command is in `HelpTopic` |
| `help_tests.rs` | The common options in the help of each command | Nothing tells you |
| `man_tests.rs` | The man pages | Nothing tells you |

Also test `--filter`, what must not happen, such as something written in a dry run, and [odd repositories](code-guide.md#tests).

**Check:** `cargo xtask check` passes. While you work, `cargo xtask test remotes` runs only the tests with this name.

### 9. Describe it

- [Commands and options](commands.md)
- The page of the usage guide that fits best, and a link to it in the [usage guide](README.md). Only add a page if none fits
- [Defaults for one command](configuration.md#defaults-for-one-command), if it has some
- The [changelog](../CHANGELOG.md), below "Unreleased". Also say there that it hides a Git alias of the same name

Then go through the [checklist](code-guide.md#checklist), and open a [pull request](../CONTRIBUTING.md#making-a-change).

## Add a subcommand

Use one if several actions work on the same thing, as those of `meta` do on the metafile. Otherwise prefer a command with an option. Do not go deeper than one level. Without a subcommand, a command must do something harmless: `gitter meta` shows the status.

`meta` is the pattern:

```text
cli/args/meta_args.rs                MetaArgs      options for all of them, such as --file
                                     MetaCommand   an enum with their names and help
                                     Meta<Name>Args  options for each
commands/meta/mod.rs                 meta()        chooses, and holds what they share
commands/meta/<name>.rs              <name>()      what it does
meta/                                the format of the file. It does not know about commands
```

1. In `meta_args.rs`, add `Meta<Name>Args` and a variant of `MetaCommand`, and re-export the struct in `args/mod.rs`. If it changes something, it has `dry_run`, and an arm in `dry_run_mut`. If it prints JSON, add it to `merge`.
2. Add `commands/meta/<name>.rs`, with a function that takes `(search, view, file, args)`, or only the directory in place of `search` if it does not use the filter. Add it to the `match` in `mod.rs` there, in a `Plan::direct` unless it searches, and to the one in `validate/mod.rs`.
3. In `command.rs`, `hide` the common options that it does not use. Its defaults go in `COMMAND_DEFAULTS` as `"meta <name>"`.
4. Test it in `meta_tests.rs`, add it to `help_tests.rs`, and describe it in [the metafile](metafile.md) and [commands and options](commands.md).

The function goes in this order: load, check everything, change the data in memory, write unless it is a dry run, report. `label.rs` is a good one to copy. `mod.rs` offers:

| Function | For |
| --- | --- |
| `load`, `write` | The metafile |
| `matching`, `find_recorded` | `--filter`, and paths and names |
| `warn`, `no_rows` | Messages |

Options that do not fit together are refused in `validate/meta.rs`. If the function cannot go on, it returns `Stop::failed`.

## Replace or rename a command

Old scripts and saved commands should still work. So keep the old name as a deprecated one: remove the command, and add it to `ALIASES` at the top of `src/cli/compat.rs`. This is the entry for `gitter bash`, which is now `gitter exec bash -c`:

```rust
Alias {
    names: &["bash", "b"],
    command: "exec",
    args: &["bash", "-c"],
    rest: Rest::Joined("<CODE>"),
}
```

- `names` are the old names. The warning shows the first one.
- `args` go before what the user typed. Leave them empty if only the name is new.
- `rest` is `Joined` if all words become one argument, or `Separate` if they stay as they are. The text is only for the warning.

The old command then prints a warning that shows the new one. This also works in saved commands and with `gitter help <NAME>`, which shows the help of the new command. It does not work for commands of `meta`, or for a section such as `[defaults.<NAME>]`.

## Add an option

| It is about | It belongs in | Position |
| --- | --- | --- |
| One command | Its own struct | After the command |
| Which repositories, and how they are listed | `RepoArgs`, and from there in `Search` or `View` | Anywhere, `global = true` |
| What is printed around commands | `OutputArgs`, and from there in `View` | Anywhere, `global = true` |
| How commands are run | `HowArgs`, and from there in `HowToRun` | Before the command or right after it, as later ones belong to the program |

Prefer the first. `validate/mod.rs` passes the others on, as only the command line, `contract.rs` and `validate` know these structs. The others are in the help of every command, and each command has to use them or refuse them.

- **Help:** the doc comment. Its first paragraph is one line without a period at the end, for `-h`. More paragraphs are full sentences, for `--help`. Man pages use the same text. Notes for developers are `//` comments, which stay out of it.
- **Switches:** a `bool` that is off by default. If people may want to turn off something that is on, use `BoolChoice` with `always` and `never`.
- **Checks:** leave them to clap, with `value_parser` for ranges and formats, `ValueEnum` for fixed words, and `conflicts_with` and `requires` for combinations.
- **Tab key:** set `value_hint`, so that it offers files only where they make sense. For free text it is `ValueHint::Other`.
- **Was it given?** If that matters, use `Option<T>`. This way, `--plain` leaves `--show-info` alone.
- **Defaults from the configuration:** add it to `COMMAND_DEFAULTS` in `config/defaults.rs`, and to [defaults for one command](configuration.md#defaults-for-one-command). Leave out options that choose repositories, or that delete or overwrite something. If it could run a program or choose a file, refuse it in the local file, in `refuse_unsafe_defaults`.
- **Docs:** [commands and options](commands.md), and for a common one also [saved commands](configuration.md#options). `--json`, `--dry-run` and `--fetch` need [more steps](#7-register-it).

## Add a placeholder

1. Add a field to `Properties` in `repository/properties.rs`, and fill it in `fill`, with a function in `repository/helper`. If the column can be aligned, add its width to `PropertyLengths` in `property_lengths.rs`.
2. Add an entry to the table in `placeholder/holder.rs`. `gitter help placeholders` lists it from there.
3. If it needs work to read, add its tag to `Needed::for_tag` in `repository/needed.rs`. Without that, the value stays empty.
4. If it is text from others, such as a name or a message, add the field to `Properties::shown` in `repository/shown.rs`, and an address also to `without_passwords`. Otherwise it could [control the terminal](architecture.md#real-values-and-shown-values) or show a password.
5. If it is useful there, add it to `--json` in `print/json.rs` and to `--long` in `print/details.rs`, and describe both in [listing](listing.md).
6. To sort by it, name it in `NAMES` in `workspace/sort.rs`, and in the help of `--sort` in `cli/args/repo_args.rs`. A number or a time also belongs in `SortValue::new` in `sort.rs`, or it is sorted as text.
7. Add it to [placeholders](placeholders.md), to `tests/scripts/print_placeholders.sh`, and to `tests/integration/placeholders_tests.rs`. A test fails if the script lacks one.

## Add a filter

1. Add it to `FilterType` in `workspace/filter/clause.rs`, and follow the compiler to where it is parsed there, and compared in `matching.rs`.
2. Name the details it reads, so that they are there when the filter runs. If `git fetch` can never change them, they may go into `SAME_AFTER_FETCH` in `needed.rs`, and into the list in [fetch first](listing.md#fetch-first).
3. Add it to `commands/help/print_filter_help.rs`, [filters](filters.md) and `tests/integration/filter_tests.rs`. If it takes no value, refuse one, as for `dirty:`.
