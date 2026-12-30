[Usage guide](README.md)

# Develop a new command

How to add a command to `gitter`, step by step, and which logic goes into which module. The [code guide](code-guide.md) has the rules behind it, and [architecture](architecture.md) shows how the parts work together.

1. [Decide what it is](#1-decide-what-it-is)
2. [Decide where the logic goes](#2-decide-where-the-logic-goes)
3. [Add the options and the name](#3-add-the-options-and-the-name)
4. [Say what to validate](#4-say-what-to-validate)
5. [Write the command](#5-write-the-command)
6. [Connect it](#6-connect-it)
7. [Register it](#7-register-it)
8. [Test it](#8-test-it)
9. [Describe it](#9-describe-it)

The example is `gitter remotes`, which shows the remote of each repository. It is not part of `gitter`, but its code works as it is here.

## 1. Decide what it is

**Is it a new command?** `gitter pull` already runs any Git command, and `gitter exec` any program. A combination of these can be a [saved command](configuration.md#saved-commands). If it does a little more than an existing command, prefer an option there. If it is about the metafile, it is a [subcommand of `meta`](code-guide.md#add-a-subcommand).

**What is it called?** One short word that is not a Git command, as it would hide that one. See [names](code-guide.md#names).

**Which plan does it need?** A command does not search or run anything in the repositories by itself. It returns a `Plan`, and `flow.rs` does the rest:

| What the command does | Plan | Copy from |
| --- | --- | --- |
| Runs one program in each repository | `Plan::each` | `commands/bash.rs` |
| Shows or changes something in the repositories that are found | `Plan::search` | `commands/tidy.rs`, or the example here |
| Does not look for repositories | `Plan::direct` | `commands/completion.rs`, `commands/man.rs` |

`gitter remotes` shows something for each repository, so it is a `Plan::search`.

## 2. Decide where the logic goes

Go through what your command has to do, and ask these questions in this order. The first "yes" decides:

| Question | It goes into | In the example |
| --- | --- | --- |
| Can it be written on the command line? | `cli/args` | `--missing` |
| Can the arguments alone show that it is wrong? | clap in `cli/args`, or else `validate` | The filter, which `validate` checks for all commands |
| Does it choose, filter or sort repositories? | Nothing to write: `find` does it | |
| Does it run a program in each repository, or handle `--jobs`, `--timeout` or failures of it? | Nothing to write: `execute` does it for `Plan::each` | |
| Is it a fact about one repository? | `repository/helper` if it is a detail such as the branch, or a file in `repository` if it is a longer question | The remotes, which `Properties` already has |
| Is it about reading or writing one kind of file? | `meta` for the metafile, `config` for the configuration | |
| Does it fill in `{_name_}` and the others? | `placeholder` | |
| Does it start or stop a program? | `program` | |
| Is it how output looks, and could another command use it? | `print`: rows and totals in `report.rs`, notes in `notes.rs` | `Report`, `Columns`, `note_if_none` |
| Is it a color, a width or the look of a message? | `style` | |
| Is it none of these, but what makes this command different? | `commands/<command>.rs` | Which rows there are, and that a missing remote is a problem |

So a command file is short. It says **what it needs**, **decides** what the facts mean, and **chooses** the rows and the outcome. If it does more, look at the table again.

### What does not belong there

| Not here | But there | Why |
| --- | --- | --- |
| Logic in `cli/args` | `validate` or the command | These are only types |
| Reading files or repositories in `validate` | `find` or the command | It checks only what the request alone can tell |
| `find_repos` or `run_per_repo` in a command | A `Plan` | Only `flow.rs` calls the stages |
| `git2` for a longer question in a command | `repository` | It can be tested and used without a command line |
| `println!` in `repository`, `workspace` or `meta` | Return the result, and print it in the command | The same facts can be rows, JSON or a filter |
| `process::exit` anywhere | Return `Stop::failed` | Only `main.rs` ends the program |
| Something about one command in `flow.rs` | The command | It has only the order of the steps |

`tests/integration/layout_tests.rs` checks who uses whom and who ends the program. The rest is up to you and the review.

### An existing command as a model

`gitter tidy` deletes merged branches. Its logic is split like this:

| Logic | Where |
| --- | --- |
| `--delete` and `--fetch` | `cli/args/tidy_args.rs` |
| `--dry-run` before the name turns off `--delete` | `cli/unused.rs`, in `merge_how` |
| Finding the repositories, and fetching first | `find` |
| Which branches are merged | `repository/finished.rs` |
| That a merged branch is a row `delete`, and one with other commits `keep` | `commands/tidy.rs` |
| Deleting a branch with `git` | `commands/tidy.rs`, started with `start` of `program` |
| How a row and the totals look | `print/report.rs` |

## 3. Add the options and the name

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
- For a `Plan::each`, add `#[command(flatten)] pub how: HowArgs`, as `BashArgs` does. This gives it `--dry-run`, `--jobs`, `--timeout`, `--json` and others after its name.
- [Add an option](code-guide.md#add-an-option) has more, such as checks by clap and values for the Tab key.

**Check:** `cargo build` now fails twice, in `validate/mod.rs` and in `commands/mod.rs`. These are the next steps.

## 4. Say what to validate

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

## 5. Write the command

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
- **For `Plan::each`**, the closure returns the command as it is shown and the one to run, for one repository. Printing, `--dry-run`, `--jobs` and the outcome are not your concern. [How a command is built](code-guide.md#how-a-command-is-built) explains `git` as an example.
- **For `Plan::direct`**, the function does all the work, and returns the outcome.

## 6. Connect it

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

## 7. Register it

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
| Is a `Plan::each` | `cli/unused.rs`: in `merge_how` next to `Bash`, and in the list of commands with `--json` in `reject_unused`. In `COMMAND_DEFAULTS`, it gets `RUN_DEFAULTS` |
| Has its own `--json` or `--dry-run` | `cli/unused.rs`, in `merge_how`, so that they also work before its name |
| Has `--fetch` | `cli/unused.rs`, in `merge_how`, and `cli/defaults.rs`, in `FETCHING` |
| Does not look for repositories | `cli/parse.rs`, in `Given::read`, if it must work with a mistake in the configuration file, and `cli/saved.rs`, in `NOT_SAVED`, if it makes no sense to save it |

**Check:** `cargo run -- help remotes` shows only options that the command uses, and `cargo run -- remotes --quiet` is refused with status 2.

## 8. Test it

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

| Test | Why |
| --- | --- |
| The exit status, standard output and standard error | Scripts rely on them |
| What must not happen: nothing deleted or written without the option, or in a dry run | It would do damage |
| Odd repositories: no commits, no remote, bare, one that cannot be opened | They are normal in a workspace |
| `--filter`, and an option that it does not use | They must work, or be refused |

A function in `repository` or `print` with many cases can have unit tests in its own file.

**Check:** `cargo xtask check` passes. While you work, `cargo xtask test remotes` runs only the tests with this name.

## 9. Describe it

- [All commands](commands.md), with each form of the command
- The page of the usage guide that fits best, and a link to it in the [usage guide](README.md). Only add a page if none fits
- [Defaults for one command](configuration.md#defaults-for-one-command), if it has some
- The [changelog](../CHANGELOG.md), below "Unreleased". Also say there that it hides a Git alias of the same name

Then go through the [checklist](code-guide.md#checklist), and open a [pull request](../CONTRIBUTING.md#making-a-change).

## When the command grows

| You want to | Change |
| --- | --- |
| Show another detail | `needed` in the command. If `Properties` does not have it yet, [add it](architecture.md#common-changes) first |
| Print JSON | An option `--json` in its struct, and the output at step 2 of [its order](#5-write-the-command) |
| Fetch first | `FetchArgs` in its struct, and `fetch` in the `Search`, as in `tidy` |
| Add a state to the rows | A `Mark` in `print/report.rs` |
| Use a part of it in another command | Move that to `repository` if it is a fact, or to `print` if it is output. Commands do not use each other |
| Split a file that became long | A directory with `mod.rs`, as `script` has. See [files and modules](code-guide.md#files-and-modules) |
