[Usage guide](README.md)

# Code guide

The rules for new code in `gitter`, and for reviews. Read [architecture](architecture.md) first: it explains how the parts work together. [Contributing](../CONTRIBUTING.md) explains the setup, the checks and pull requests.

**Must** means that a pull request needs a reason to do otherwise. **Prefer** leaves room for judgment. If the code and this guide disagree, fix one of them in the same pull request.

| Design | Build | Write |
| --- | --- | --- |
| [The command line](#the-command-line) | [How a command is built](#how-a-command-is-built) | [Output and messages](#output-and-messages) |
| [Where code belongs](#where-code-belongs) | [Add a command](#add-a-command) | [Errors](#errors) |
| [Files and modules](#files-and-modules) | [Add a subcommand](#add-a-subcommand) | [Several things at once](#several-things-at-once) |
| | [Add an option](#add-an-option) | [Safety](#safety) |
| | [Tests](#tests) | [Rust style](#rust-style) |
| | [Checklist](#checklist) | [Dependencies](#dependencies) |

[Where the rules come from](#where-the-rules-come-from) has more to read.

## The command line

1. **Git comes first.** `gitter pull` runs `git pull` everywhere. A new command hides a Git command or alias of the same name, so it must not have the name of a Git command. It can still break somebody's alias, so add few. `gitter git <NAME>` is the way around it.
2. **Choosing repositories is the same everywhere.** `-C`, `-d`, `-f` and `--sort` mean the same for each command, before or after its name. A command must not have its own options for this.
3. **An option is used or refused, never ignored.** If the filter were ignored, `gitter -f name:api meta remove web` would remove `web`. A command hides the common options that it does not use, and `gitter` then stops with status 2.
4. **Showing is safe, changing is asked for.** A command that deletes only shows by default, and needs an option to do it: `tidy --delete`. One that writes has `-n`, `--dry-run`, which shows the same rows.
5. **One failure does not stop the rest.** Go on, list the failures at the end, and exit with status 1.
6. **Check first, then change.** Find all mistakes before writing, as `meta add -` does. A refused command changes nothing.
7. **People and programs get different output.** Text is for people, `--json` for programs.
8. **Results go to standard output, everything else to standard error.** `gitter ... | sort` must not get notes or totals.
9. **Say what to do next.** A message names the problem, with a tip if there is a way out.
10. **The command line wins**, then the local configuration file, then the one of the user, then the default. A forgotten default must never change what is deleted or where commands run.
11. **Pay only for what is shown.** Read slow details only if something needs them.
12. **Never ask.** A question stops a script. Refuse, and name the option that allows it, such as `--force`. The programs that `gitter` runs may ask.
13. **It can be run again.** After a failure or Ctrl-C, the same command does the rest: `meta sync` clones only what is missing. Do not count on cleaning up at the end, as `gitter` can be stopped at any time.

### Names

| What | Rule | Example |
| --- | --- | --- |
| Command | One short word in lower case | `list`, `tidy` |
| Subcommand | A verb, or the thing it shows | `meta add`, `meta status` |
| Short name | Only for commands typed all day, with `visible_alias` | `ls`, `g` |
| Old name | Keeps working, with a hidden `alias` | `meta save` for `dump` |
| Option | Always a long name. A short one only if it is used often | `--dry-run`, `-n` |
| Value | Capital letters that say what it is | `<EXPRESSION>`, `<WHEN>`, `<N>` |

- The same idea has the same name everywhere: `--dry-run`, `--json`, `--fetch`, `--jobs`, `--force`. Look for an existing name first.
- These letters are taken, and must not mean something else in a command: `-C -d -t -f -a -s -r -c -i -q`, and `-n -j` for how to run. So `meta add` uses `-N` for `--name`.
- Do not accept the start of a name, such as `gitter comp`. A later command with the same start would break it.

### Exit status

| Status | When |
| --- | --- |
| `0` | It worked, or there was nothing to do |
| `1` | It failed in a repository, found a problem, or could not do its work. Also if a file or directory from the command line cannot be opened |
| `2` | The command line or configuration is wrong, and nothing ran |

Three problems are only a warning, with status 0: a repository that `list` cannot open, one for which the filter cannot be checked, and a directory that the search cannot open.

### What must stay the same

People have scripts that rely on these:

- commands and options: their names, meaning and defaults
- placeholders and filters
- the exit status, and the fields of `--json`
- the format of the configuration files and the metafile

Adding is fine, so prefer it to changing. Renaming or removing breaks scripts. It is allowed while the version is `0.y.z`, but needs a reason, and `**Breaking:**` in the [changelog](../CHANGELOG.md) with what to do instead. Text for people may change at any time.

## Where code belongs

| You write | It belongs in |
| --- | --- |
| Options and commands | `cli` |
| Mistakes that the command line alone shows, if clap cannot check it | `validate` |
| The order of the steps, from the arguments to the outcome. Not what a single command does | `flow.rs` |
| What a command does, step by step | `commands/<command>.rs` |
| How commands find their repositories | `find` |
| How commands run something in each repository | `execute` |
| How the details of a repository look | `print` |
| Rows with a state and totals | `print/report.rs` |
| Notes and warnings that several commands print | `print/notes.rs` |
| Starting and stopping other programs | `program` |
| Finding, filtering and sorting repositories | `workspace` |
| Facts about one repository, read with `git2` | `repository/helper` |
| Longer questions about one repository | A file in `repository`, such as `finished.rs` for `tidy` |
| The metafile: format, checks, reading, writing | `meta` |
| The configuration files | `config` |
| What may be shown of an address | `address.rs` |
| Replacing a file in one step | `replace.rs` |
| What these exchange, and how a command ends | `contract.rs` |
| Placeholders, and their quoting in shells | `placeholder` |
| Colors, widths, the look of messages | `style` |
| Macros that print | `macros` |
| Topics of `gitter help` | `commands/help` |

**Dependencies must point one way:** `flow.rs` is at the top. Below it are the stages `cli`, `validate`, `commands`, `find` and `execute`, then `print` and `contract.rs`, and the others use none of these. A stage must not use another one: only `flow.rs` calls them. All it may use of `cli` are the options in `cli/args`. Only `completion`, `help`, `man` and `run` may use more, as the command line is their topic. Pass in what the others need as plain values. `tests/integration/layout_tests.rs` has the parts from top to bottom, and fails if one uses another above it, if a stage uses another, if something ends the program that [may not](#errors), or if clap is used outside `cli`, `commands` and `config`. Add a new module there.

A command, or `repository`? Ask if it would still make sense without a command line. `finished_branches` in `repository/finished.rs` finds the branches that can go. `tidy.rs` decides what to print, what to delete and which outcome that is.

## Files and modules

A file has one topic, and a module hides how it works. People should find a file by its name, and understand it without reading the others.

### Design a module

Answer these before you write the code:

1. **What is it for?** One sentence without "and", or it is two modules. It becomes the `//!` line at the top: `//! Finds branches that are no longer needed, for gitter tidy.`
2. **What do others need from it?** Prefer one or two functions, and the types that they return. `finished.rs` offers `finished_branches` and its result, and hides how it finds them.
3. **What does it need?** Pass it in. With a `&Repository` or `&Path`, it can be used and tested anywhere, with a `&Search` only by what is above `contract.rs`.
4. **What may it depend on?** See [where code belongs](#where-code-belongs). If two modules need each other, move what both need to a third, or make them one.

Keep code that decides apart from code that reads or prints. `State` in `finished.rs` says what a branch is, and `tidy.rs` turns it into a row.

### Where to put it

| What you have | Where it goes |
| --- | --- |
| A command | `commands/<command>.rs`, with one public function of the same name |
| Its options | `cli/args/<command>_args.rs`, one struct with a name that ends in `Args`. `run_args.rs` and `meta_args.rs` hold several that belong together |
| A command with subcommands | A directory: `mod.rs` chooses, and each subcommand has a file |
| A command with several parts | A directory too, such as `script` and `help` |
| A detail of a repository | `repository/helper/get_<detail>.rs`, and its function starts with `get_` too. Closely related ones may share a file |
| A function that only one file uses | In that file, private |
| A function that a second file in the directory needs | Where its topic is, or in a file named after what it does |
| Something with another topic than its file | A new file, also if it is short |
| A file with several topics that belong together | A directory |

- Name a file after its topic or main function: `finished.rs`, `find_repos.rs`. Do not make a `utils.rs`, `common.rs` or `types.rs`: everything fits in there, and nobody finds it again. Types belong next to the code that uses them.
- Prefer files below 250 lines. In a longer one, look for a second topic instead of cutting it in half. A table such as `holder.rs` may be long.
- Do not split so far that one has to read five files to follow one thing.

### Directories

Make one if a topic has parts of its own, like the filter:

```text
workspace/filter/
  mod.rs        Filter and check_filter: all that others can use
  parser.rs     reads clauses, `&&`, `||`, `!` and parentheses
  clause.rs     one clause, such as `!name:api+`
  matching.rs   whether a repository matches, and what must be known for that
```

- Each file is a step or a part, not "the rest". They can use each other, but others only see `mod.rs`.
- `mod.rs` has the `//!` text for the whole, lists the files, and re-exports. It may also have what the parts share, as in `commands/meta/mod.rs`, or a small type that is the face of the module, such as `Filter`.
- Use `<name>/mod.rs`, not `<name>.rs` next to a directory. The Rust book prefers the second, but one way is easier to follow. The directory next to `completion.rs` has only scripts.
- Do not go deeper than three directories below `src`.

### What others can see

- Start private. Use `pub(super)` for the files of the same module, as in `config`, and `pub` for others.
- List files with `mod`, and offer single names with `pub use`. Use `pub mod` if others need many names, or if the file name makes the call clearer, as in `store::load`.
- Each name has one path: do not re-export it twice, and prefer not to re-export names of a library.
- Write out names instead of `use module::*`, so that everybody sees where they come from. Only unit tests use `super::*`.
- Fields are `pub` in a struct that only holds data, such as `Properties`. If some values would be wrong, keep them private and offer a function that checks, as for `Filter`.

### Inside a file

From top to bottom:

1. `//!`, if the file name does not say it all
2. In `mod.rs`: the list of files
3. Imports, in one block without empty lines
4. Constants, and the types that the public functions use
5. Public functions, the most important first
6. Private functions, in the order in which they are used
7. Unit tests, in `mod tests`

A constant or type for only one function may stand right before it. Code for one system stays in one place, with the same functions for all: `program/stop.rs` has a `system` module for Unix and one for the others, and its users need not know.

### Move or split code

- Do it in a `refactor:` commit of its own, which does not change what the code does.
- Unit tests move along. Tests in `tests/integration` must pass without a change.
- Prefer to change all uses at once instead of keeping the old path, as nothing outside this project uses it.
- Update the [table of modules](architecture.md#modules) if a directory is new, or does something else now.

## How a command is built

Every command has three parts:

```text
cli/args/tidy_args.rs                TidyArgs       what can be written on the command line
cli/args/mod.rs                      GitterCommand  the name of the command, and its line in the help
commands/tidy.rs                     tidy()         what it does
```

The function does not search or run anything in the repositories. It returns a `Plan`, which says what it needs, and `flow.rs` does it. `plan` in `commands/mod.rs` connects the command to its function.

It takes only what it needs of these, always in this order: `Search` says where to look for repositories, and `View` how the output looks. It takes `Search` by value to add what it needs itself: the details to read, and what to fetch. If something can go wrong before the search, such as reading a script, it returns `Result<Plan, Stop>`. The plan borrows the options and the `View`, so nothing has to be cloned.

```rust
// Works on what the search finds.
pub fn list<'a>(search: Search, view: &'a View, args: &'a ListArgs) -> Plan<'a>
// Runs something in each.
pub fn git<'a>(search: Search, view: &View, args: &'a GitArgs) -> Plan<'a>
// A subcommand of meta, which reads the metafile before the search.
pub fn dump<'a>(search: Search, view: &'a View, file: PathBuf, args: &'a MetaDumpArgs) -> Result<Plan<'a>, Stop>
```

The work of a command ends with `Result<Outcome, Stop>`: `Good` or `Problems` if it did its work, and a `Stop` if it cannot go on.

### Three kinds of command

**`Plan::each`: it runs a program in each repository**, like `git`, `exec`, `bash` and `script`. Build the command, and leave the rest to the flow and `run_per_repo`: printing, running several at once, `--dry-run`, `--timeout`, `--json`, failures and the outcome. Do not write another loop that runs commands. How the results look is in `show_text.rs` and `show_json.rs`: they must not decide what runs or what counts as failed.

```rust
pub fn git<'a>(search: Search, view: &View, args: &'a GitArgs) -> Plan<'a> {
    let args_template = args.args.join(" ");
    let search = Search {
        needed: needed_for_info(view) | needed_for(&args_template),
        ..search
    };
    Plan::each(search, move |status| {
        let shown = render_template_args(&args.args, &status.without_passwords());
        let shown = command_line("git", &shown);
        let args = render_template_args(&args.args, status);
        let command = command("git", &args, &status.repo_path);

        (shown, command)
    })
}
```

The line that is shown is built without passwords, but the command needs the real address. The joined text only serves to find placeholders. The arguments must stay a list, as joining and splitting breaks those with spaces.

**`Plan::search`: it shows or changes something for each repository**, like `list`, `tidy`, `meta status` and `meta dump`. Except for `list`, they print rows with `Report`. The [next part](#add-a-command) builds one.

**`Plan::direct`: it does not look for repositories**, like `completion`, `man`, `help` and most subcommands of `meta`. Its function does the work and returns the outcome, and `plan` wraps it. Only make it `async` if it awaits something, as `meta sync` does. `completion`, `man` and `help` must also work if the configuration file has a mistake, so they use `command_without_config`.

### The steps

A command that works on repositories goes through this, in this order. The [diagram](architecture.md#from-the-command-line-to-the-output) shows what `find_repos` and `run_per_repo` do.

1. Before it starts, `validate` refuses a wrong filter or sort order, and options that do not go together. The command gets a `Search` with the checked filter.
2. The function sets what it needs in the `Search`, and returns a `Plan`. Nothing is changed yet.
3. The flow calls `find_repos`: search, filter, read, sort and measure. With a `fetch` in the `Search`, it also fetches at the right moment. Search only once. Before work that can take long without any output, as fetching does, print a note to standard error, but not with `--json`. Set `needed` to only the details you use: `Needed::REMOTE`, not `Needed::ALL`.
4. The closure of the plan gets a `Found`, with the repositories and the `Search`. It starts with `warn_all_undecided`, which names those for which the filter cannot be checked.
5. With `--json`, print and return, without notes or totals.
6. `note_if_none`, which says why there is nothing.
7. Do the work, and collect failures.
8. Print the rows, then the totals with `summary`.
9. Return `Outcome::of(report.has_problems())`.

## Add a command

The example is `gitter remotes`, which shows the remote of each repository. It is not part of `gitter`.

**1. Options:** `src/cli/args/remotes_args.rs`

```rust
use clap::Args;

#[derive(Args, Debug)]
pub struct RemotesArgs {
    /// Only the repositories that have no remote
    #[arg(long)]
    pub missing: bool,
}
```

**2. Name:** add `mod remotes_args;` and `pub use remotes_args::RemotesArgs;` to `args/mod.rs` there. In `GitterCommand`, which is in the same file, add:

```rust
    /// Show the remote of each repository
    Remotes(RemotesArgs),
```

**3. Work:** `src/commands/remotes.rs`

```rust
use crate::address::without_password;
use crate::cli::args::RemotesArgs;
use crate::contract::{Found, Outcome, Plan, Search, View};
use crate::print::{Columns, Mark, Report, note_if_none, warn_all_undecided};
use crate::repository::needed::Needed;

pub fn remotes<'a>(search: Search, view: &'a View, args: &'a RemotesArgs) -> Plan<'a> {
    let search = Search { needed: Needed::REMOTE, ..search };
    Plan::search(search, move |found| Ok(show_remotes(&found, view, args)))
}

fn show_remotes(Found { search, repos, .. }: &Found, view: &View, args: &RemotesArgs) -> Outcome {
    warn_all_undecided(repos);
    note_if_none(search, repos);
    if repos.props.is_empty() {
        return Outcome::Good;
    }

    let rows: Vec<_> = repos
        .props
        .iter()
        .map(|props| (props.shown_repo(), props.remotes.first()))
        .filter(|(_, remote)| !args.missing || remote.is_none())
        .collect();

    let columns = Columns::new(view, rows.iter().map(|(path, _)| (path.as_str(), "")));
    let mut report = Report::new(view, columns, &[Mark::Ok, Mark::Missing], false);
    for (path, remote) in &rows {
        match remote {
            Some(remote) => report.path(Mark::Ok, path, &without_password(&remote.fetch_url)),
            None => report.path(Mark::Missing, path, "no remote"),
        }
    }
    report.summary("All repositories have a remote.");
    Outcome::of(report.has_problems())
}
```

It prints:

```text
missing  ./one  no remote
ok       ./two  https://example.com/two.git
1 ok, 1 missing
```

**4. Connect it:** add `mod remotes;` and `use remotes::remotes;` to `src/commands/mod.rs`, and the command to the `match` of `plan` there. `src/flow.rs` stays as it is. The `match` in `src/validate/mod.rs` needs it too: here `searched`, as the command looks for repositories.

```rust
        GitterCommand::Remotes(args) => remotes(search, view, args),
```

**5. Register it.** Neither the compiler nor most tests remind you of these. Only a missing or new `HelpTopic` makes one fail, in `completion_tests.rs`.

| File | What to add |
| --- | --- |
| `cli/args/help_args.rs` | The command in `HelpTopic`, for `gitter help remotes` |
| `cli/command.rs` | `hide` the common options that it does not use, here `OUTPUT`. This also refuses them |
| `config/defaults.rs` | Its options in `COMMAND_DEFAULTS`, if some [can have a default](#add-an-option) |
| `cli/unused.rs` | Only if it takes `--jobs`, `--dry-run` or `--json` before its name: hand them over in `merge_how`, or they are refused |
| `cli/defaults.rs` | Only if it has `--fetch`: its name in `FETCHING` |
| `cli/parse.rs`, `cli/saved.rs` | Only if it does not look for repositories: its name in `Given::read` and `NOT_SAVED` |

**6. Test it.** Add `tests/integration/remotes_tests.rs`, listed in `tests/main.rs`, and the command to the lists in `help_tests.rs`, `completion_tests.rs` and `man_tests.rs`.

**7. Describe it** on the page that fits best, and link it in the [usage guide](README.md). Add a new page only if none does. Add it to [all commands](commands.md) and to the [changelog](../CHANGELOG.md), which also says if it hides a Git alias.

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
4. Test it in `meta_tests.rs`, add it to `help_tests.rs`, and describe it in [metafile](metafile.md) and [all commands](commands.md).

The function goes in this order: load, check everything, change the data in memory, write unless it is a dry run, report. `label.rs` is a good one to copy. `mod.rs` offers:

| Function | For |
| --- | --- |
| `load`, `write` | The metafile |
| `matching`, `find_recorded` | `--filter`, and paths and names |
| `warn`, `no_rows` | Messages |

Options that do not fit together are refused in `validate/meta.rs`. If the function cannot go on, it returns `Stop::failed`.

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
- **Defaults from the configuration:** add it to `COMMAND_DEFAULTS`, unless it chooses repositories, or deletes or overwrites something. If it could run a program or choose a file, refuse it in the local file, in `refuse_unsafe_defaults`.

[Architecture](architecture.md#common-changes) lists the steps for placeholders and filters.

## Output and messages

- **Printing:** use `println!` and `eprintln!` of this crate, and import `crate::println`. They take the color out where it is not wanted, so always build text with color, and never check for a terminal yourself. If standard output cannot be written, for example because the disk is full, `println!` ends the commands that still run, and exits with a message and status 1. Those of the standard library and of `anstream` panic.
- **Colors** come from `STYLE`. Add a new one to `Palette`.
- **Rows** about repositories go through `Report`. For a new state, add a `Mark` with its word, its color, and whether it is a problem.
- **Columns:** align with `display_width` and `padding`, never with `len` or `{:<10}`. Follow `--align never`.
- **Addresses** have no passwords when they are saved or printed, also in JSON: use `without_password`, `Properties::shown` or `Metadata::shown_url`. Only commands and filters get the real one.
- **Paths:** people see `./libs/api`, from `shown_repo` or `shown_path`. Commands and JSON get `libs/api`, from `repo` or `json_path`.
- **Text of others**, from files or repositories, must not control the terminal. Print it with `show_controls`, or `one_line` if it must stay on one line. `Properties::shown` does that for the details of a repository.
- **JSON** is built with `serde_json`. An unknown value is `null`, not an empty text or a missing field. Nothing found is `[]`.

### Messages

| Kind | How | Looks like |
| --- | --- | --- |
| Error | `print_error!` | `error: cannot read script x.sh: No such file or directory` |
| Warning | `print_warn!` | `warning: libs/api has no commits, so its age is unknown` |
| Tip | `tip`, at the end of one of them | `  tip: overwrite it with --force` |
| Note | `eprintln!` | `No repositories match the filter (12 found).` |

- Notes are sentences. The others start with a small letter and have no period at the end.
- Write for somebody who does not know the code: what happened, why, and how to go on. What matters most comes last, next to the prompt.
- Say what is wrong and with what: `cannot read <FILE>: <reason>`. For an `io::Error`, `reason` gives the text without the error number.
- Put commands and options that can be typed in backticks, except options in the middle of a sentence, such as --filter.
- Use simple words, and the same word for the same thing: repository, metafile, workspace, label.
- Count correctly: `1 repository`, `2 repositories`.

## Errors

- **Below `contract.rs`**, code must return `Result<T, String>` with a finished message, or `Option` if there is nothing to explain. The command decides if that is an error, a warning or a row.
- **In the stages**, code that cannot go on returns a `Stop`: `Stop::failed`, with status 1. `validate` returns `Stop::refused` for the command line, with status 2. Do not print the message, as `main.rs` does that.
- **Who may exit:** only `main.rs`, the parsing in `cli`, `help` through clap, and `println!` if it cannot print.
- **A problem with one repository** is a row with `Mark::Failed`, not the end.
- **Do not swallow** an error that changes the result. A metafile that cannot be read is an error, not an empty one.
- **Odd repositories** are normal: no commits, a detached `HEAD`, bare, no remote, names that are not UTF-8. Functions in `repository/helper` return an empty value for these.
- **A panic** means a mistake in `gitter`, never a problem of the user. If it happens in one repository, `or_crashed` in `crash.rs` reports it there and the others go on, so put it around new code that reads or changes a repository on its own. That is only a safety net: anywhere else, a panic ends `gitter`.
  - No `unwrap` outside tests, except for a fixed `Regex::new`.
  - `expect` only for what cannot happen, with the reason as its text: `.expect("a command of gitter")`. Anything that depends on files, Git or the user can happen.
  - No `[index]`, slices of text or `/` with values from outside. Prefer `get`, `split_once` and the like.

## Several things at once

- **Limit it.** Never start as much at once as there are repositories. `run_bounded` in `workspace/repositories.rs` reads repositories, `run_parallel` runs programs, and `meta sync` limits its clones with a semaphore.
- **Blocking work**, which is `git2`, files and programs, belongs in `spawn_blocking` if the code is `async`.
- **Only one place prints.** Work returns its result, and the caller prints it in the order of the repositories, the same with `--jobs 1` and `--jobs 8`. Only `meta sync` shows rows as clones finish.
- **Locks** are held for a moment, never while a program runs or something is printed.
- **No input:** several programs cannot share it. Prefer to turn off questions in those that `gitter` starts by itself, as `fetch` does with `GIT_TERMINAL_PROMPT`.
- **Stopping:** start every program that can take a while with `run_parallel` or `start` of `program`, so that it ends if `gitter` is stopped. Give it a process group of its own only with a time limit: it could not ask for a password then.

## Safety

`gitter` works with repositories, metafiles and configuration files that other people wrote. A change to any of these rules needs a test in `tests/integration/security_tests.rs`.

- **A value must never become code.** Use `render_shell` or `render_shell_args` for text that a shell evaluates. [Architecture](architecture.md#values-never-become-code) explains how it works.
- **Start programs with a list of arguments**, with `command` of `program`. Never build a line for `sh -c`.
- **A value must not become an option.** A list alone does not help: `git fetch` reads `--upload-pack=...` as an option, and runs the program in it. Put `--` before values that could start with a hyphen, or refuse them, as `Metadata::validate` does. If a commit or branch must stand before the `--`, use `git2`, or refuse the hyphen.
- **Never run something, or take a setting, from a repository that was found.** Read with `git2` instead of starting `git`: it is faster, and the configuration of a repository can name programs that `git` runs.
- **Paths from a metafile** must stay in the workspace.
- **No option for a password or token**, as other programs can see the command line. Git has its own ways to sign in.
- **Files that people would miss** are replaced with `replace_file` in `replace.rs`, never written over with `fs::write`. If `gitter` is stopped or the disk is full, the old file is still there. It also keeps the permissions and symbolic links.
- **A script or test that deletes** must stop at the first error, and delete only what it created. If `cd` fails and the script goes on, it deletes in the wrong directory.
- **`unsafe`** is only for calls to the system or to libgit2 that have no safe version. Keep the block small, and say in a `// SAFETY:` comment why it is right, not what it does. A signal handler may only call what is allowed there.

## Rust style

`cargo xtask check` decides about formatting and Clippy. Beyond that:

- **Names:** functions are verbs or what they return (`find_repos`, `shown_repo`), and yes-or-no functions read like it (`has_problems`, `is_ignored`).
- **Comments** say why, not what. A public function that is not obvious has a `///` with what a caller must know. An example often says more than a sentence.
- **Arguments:** take `&str`, `&Path` and slices, and return values that the caller owns. Do not `clone` only to please the compiler. Pass on `&Search`, `&View` or `&HowToRun` instead of many single fields.
- **Flow:** prefer `let ... else` and early returns to nested blocks, iterators for turning lists into others, and loops for doing things.
- **Constants:** name a value that appears twice or needs an explanation, with a `const` near its use. For limits and times, prefer to say why it is this number.
- **Warnings:** turn one off with `#[expect(...)]` on the smallest part, not `#[allow(...)]`, as it tells you when it is no longer needed. In new code, say why with `reason = "..."`.
- **Nothing for later:** add a function, option or type when something needs it.
- **Speed:** measure first, with `cargo bench` or a workspace of a few hundred repositories, and put the numbers in the pull request.

## Dependencies

Each one runs with the rights of the user, and can break or be taken over. Prefer the standard library, what is there, or a few lines of your own.

- **A new one:** say in the pull request why it is worth it. Look at who maintains it, whether its license fits AGPL-3.0, whether it has a build script, and what it brings along (`cargo tree`). Turn off features that are not used.
- **Known problems:** prefer to run `cargo audit` when you add or update one. It is not part of `cargo xtask check`.
- **`Cargo.lock`** is not part of the repository, on purpose. Each build takes the newest versions that `Cargo.toml` allows, so ask there for the oldest one that has what you use. If something suddenly breaks, a new version of a dependency can be the reason: compare with `cargo tree`.
- **`rust-version`** in `Cargo.toml` is a promise too. Raise it only if something needs it, and say so in the changelog.

## Tests

Tests run the real program on real repositories, in `tests/integration`, with a file for each command or topic. Unit tests, in the file of the code, are only for pure functions with many cases, such as quoting or reading times. Only `layout_tests.rs` reads the code itself.

```rust
use crate::support::{gitter_command, init, outcome, temp_dir};

#[test]
fn remotes_reports_repositories_without_one() {
    let root = temp_dir("remotes-missing");
    init(&root.join("one"));

    let (status, out, err) = outcome(gitter_command(&root).arg("remotes"));

    assert_eq!((status, out.as_str()), (1, "missing  ./one  no remote\n"));
    assert_eq!(err, "1 missing\n");
}
```

- **Setup:** use the helpers of `tests/support`: `temp_dir`, `init`, `git`, `gitter_command`, `outcome`. They keep the settings of your computer out of the test. New tests make their own repositories in `temp_dir`, and do not depend on those in `.local`. Scripts that tests run are in `tests/scripts`.
- **Name:** what is true, such as `tidy_deletes_only_what_is_merged_and_only_if_asked_to`.
- **Check** the exit status, standard output and standard error, and the whole text where you can. Write down the result that you expect, and do not compute it the way the code does.
- **Also test what must not happen:** nothing written in a dry run, nothing deleted without the option.
- **A fix** comes with a test that fails without it. Try that once.
- **Any computer:** a test must not need the network, or a time or name of this computer. Skip it if a shell is not installed.

## Checklist

For the author, before the pull request, and for the reviewer:

- [ ] It follows the [ideas of the command line](#the-command-line): nothing is ignored, deleting is asked for, it never waits for an answer, it can be run again, and names match those that exist.
- [ ] It breaks nothing that [must stay the same](#what-must-stay-the-same), or the changelog says so with `**Breaking:**`.
- [ ] Results are on standard output, the rest on standard error, and the exit status is right.
- [ ] Code is [where it belongs](#where-code-belongs), and uses only what is below it.
- [ ] Each new file has [one topic](#files-and-modules) and a name that says it, and only what others need is `pub`.
- [ ] It returns a `Plan` instead of searching or running by itself, prints rows with `Report`, and reads only the needed details.
- [ ] A new command or option is [registered](#add-a-command) in the help, the hidden options and the defaults.
- [ ] Text from others cannot become code, an option or a control character.
- [ ] It works for a repository without commits, without a remote, and with a detached `HEAD`.
- [ ] No `unwrap`, and each `unsafe`, `expect` and `#[expect(...)]` says why.
- [ ] A new dependency is worth it, and `Cargo.lock` is not in the commit.
- [ ] There are tests, also for what must not happen. A fix has one that failed before.
- [ ] `docs` and the changelog are up to date, and `cargo xtask check` passes.

## Where the rules come from

Most rules come from this project. These are good to read if one is missing here. If they disagree with this guide, the guide counts.

| About | Read |
| --- | --- |
| The command line | [Command Line Interface Guidelines](https://clig.dev/), [NO_COLOR](https://no-color.org/) |
| Rust | [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/checklist.html), [Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/guidelines/checklist/), [Modules in files](https://doc.rust-lang.org/book/ch07-05-separating-modules-into-different-files.html), [To panic or not to panic](https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html) |
| Calling Git | [gitcli](https://git-scm.com/docs/gitcli), and the part about security in [git](https://git-scm.com/docs/git) |
| Dependencies | [RustSec](https://rustsec.org/), [the Cargo book on dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html) |
| Versions and changes | [Semantic Versioning](https://semver.org/), [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) |

Two rules differ from the first one on purpose. It advises against running unknown words as another command, but `gitter pull` is what `gitter` is for. It also suggests asking before something dangerous. `gitter` shows it, and needs an option.
