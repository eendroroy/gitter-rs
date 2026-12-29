[Usage guide](README.md)

# Code guide

The rules that keep the code of `gitter` consistent: how the command line should feel, where code belongs, and how to build a command. Follow it for new code, and point to it in reviews.

- [Architecture](architecture.md) explains how the existing parts work together. Read it first.
- [Contributing](../CONTRIBUTING.md) explains the setup, the checks and pull requests.

**Must** means that a pull request needs a reason to do otherwise. **Prefer** leaves room for judgment. If the code and this guide disagree, fix one of them in the same pull request.

Contents: [the command line](#the-command-line) · [where code belongs](#where-code-belongs) · [how a command is built](#how-a-command-is-built) · [add a command](#add-a-command) · [add a subcommand](#add-a-subcommand) · [add an option](#add-an-option) · [output and messages](#output-and-messages) · [errors](#errors) · [safety](#safety) · [Rust style](#rust-style) · [tests](#tests) · [checklist](#checklist)

## The command line

These ideas decide most questions about how a new command should behave.

1. **Git comes first.** `gitter pull` runs `git pull` everywhere. The name of a new command hides a Git command or alias of the same name, so it must not be the name of a Git command. `gitter git <NAME>` stays the way around it.
2. **Choosing repositories is the same everywhere.** `-C`, `-d`, `-f` and `--sort` mean the same for each command, before or after its name. A command must not have options of its own for this.
3. **An option is used or refused, never ignored.** `gitter -f name:api meta remove web` would remove `web` if the filter were ignored. A command that has no use for a common option hides it from its help, and `gitter` then stops with status 2.
4. **Showing is safe, changing is asked for.** A command that deletes something shows it by default and needs an option to do it, as in `tidy --delete`. One that writes has `-n`, `--dry-run`, which shows the same rows.
5. **One failure does not stop the rest.** Go on with the other repositories, list the failures at the end, and exit with status 1.
6. **Check first, then change.** Find all mistakes before writing anything, as `meta add -` does. A refused command leaves everything as it was.
7. **People and programs get different output.** Text for people may change. `--json` is for programs: fields may be added, but renaming or removing one is a breaking change.
8. **Results go to standard output, everything else to standard error.** `gitter ... | sort` must not get notes or totals.
9. **Say what to do next.** A message names the problem, and adds a tip if there is a way out.
10. **The command line wins.** An option comes before the local configuration file, that before the file of the user, and that before the default. A forgotten default must never change what is deleted or where commands run.
11. **Pay only for what is shown.** Slow details are read only if something needs them.

### Names

| What | Rule | Example |
| --- | --- | --- |
| Command | One short word in lower case | `list`, `tidy` |
| Subcommand | A verb, or the thing it shows | `meta add`, `meta status` |
| Short name | Only for commands typed all day, with `visible_alias` | `ls`, `g` |
| Old name | Keep it working with a hidden `alias` | `meta save` for `dump` |
| Option | A long name always. A short one only if it is used often | `--dry-run`, `-n` |
| Value | Capital letters that say what it is | `<EXPRESSION>`, `<WHEN>`, `<N>` |

The letters of the common options are taken: `-C -d -t -f -a -s -r -c -i -q`, and `-n -j` for how to run. Do not give them another meaning in a command. This is why `meta add` uses `-N` for `--name`.

The same idea has the same name everywhere: `--dry-run`, `--json`, `--fetch`, `--jobs`, `--force`. Look for an existing name before you make a new one.

### Exit status

| Status | When |
| --- | --- |
| `0` | It worked, or there was nothing to do |
| `1` | It failed in a repository, found a problem, or could not do its work |
| `2` | The command line or configuration is wrong, and nothing ran |

A file or directory that cannot be opened is 1, even if it was named on the command line.

## Where code belongs

| You write | It belongs in |
| --- | --- |
| Options and commands, and which fit together | `cli/gitter` |
| What a command does, step by step | `cli/processor/<command>.rs` |
| Something that several commands do | `cli/processor/helper` |
| How the details of a repository look | `cli/processor/print` |
| Rows with a state and totals | `cli/processor/report.rs` |
| Finding directories | `directory` |
| Facts about one repository, read with `git2` | `repository/helper`, one file for each |
| Longer questions about a repository | A file in `repository`, such as `finished.rs` for `tidy` |
| The metafile: format, checks, reading, writing | `meta` |
| The configuration files | `config` |
| Placeholders, and their quoting in shells | `placeholder` |
| Colors, widths, the look of messages | `style` |
| Topics of `gitter help` | `help` |

**Dependencies must point one way:** `cli` uses the others, and they do not use `cli`. Pass in what they need as plain values. `help` is the exception, as it shows the options.

To decide between a processor and `repository`, ask: would this still make sense without a command line? `finished_branches` in `repository/finished.rs` finds the branches that can go. `tidy.rs` decides what to print, what to delete and how to exit.

### Files

- One command for each file in `cli/processor`, with one public function of the same name.
- One struct of options for each command, in `cli/gitter/<command>_args.rs`. `run_args.rs` and `meta_args.rs` hold several that belong together.
- A command with subcommands is a directory: `mod.rs` chooses and holds what they share, and each subcommand has a file.
- `mod.rs` files list modules and re-export with `pub use`. Keep modules private, unless others need more than a name or two.
- Prefer files below 250 lines. Split by topic, not by size.

## How a command is built

Every command has the same three parts:

```text
cli/gitter/tidy_args.rs     TidyArgs       what can be written on the command line
cli/gitter.rs               GitterCommand  the name of the command, and its line in the help
cli/processor/tidy.rs       tidy()         what it does
```

`main.rs` connects them, and has no logic of its own. The function takes the options that it needs by reference, always in this order:

```rust
pub async fn list(repo: &RepoArgs, args: &ListArgs)                      // reads repositories
pub async fn git(repo: &RepoArgs, cmd: &OutputArgs, args: &GitArgs)      // runs something in each
pub async fn status(repo: &RepoArgs, file: &Path, args: &MetaStatusArgs) // a subcommand of meta
```

Only make it `async` if it awaits something, such as `find_repos`.

### Three kinds of command

**It runs a program in each repository**, like `git`, `exec`, `bash` and `script`. Build the command, and leave the rest to `run_per_repo`. It prints, runs several at once, and handles `--dry-run`, `--timeout`, `--json`, failures and the exit status:

```rust
pub async fn git(repo: &RepoArgs, cmd: &OutputArgs, args: &GitArgs) {
    let args_template = args.args.join(" ");
    let repos = find_repos(repo, cmd.shows_info(), needed_for(&args_template)).await;

    run_per_repo(repo, cmd, &repos, |status| {
        let args = render_template_args(&args.args, status);
        let shown = command_line("git", &args);
        let command = command("git", &args, &status.repo_path);

        (shown, command)
    });
}
```

The joined text only serves to find placeholders. The arguments themselves must stay a list: joining and splitting them breaks those with spaces. Do not write another loop that runs commands.

**It shows or changes something for each repository**, like `tidy` and `meta`. It prints rows with `Report`. [Add a command](#add-a-command) shows one.

**It does not look for repositories**, like `completion`, `man` and `help`. It must also work if the configuration file has a mistake, so it uses `command_without_config`.

### The steps

A command that works on repositories goes through these steps, in this order:

1. Refuse wrong combinations of options, if clap cannot.
2. `fetch`, if it has `--fetch`.
3. `find_repos`. It searches, filters, sorts and measures. Ask only for the details you use: `Needed::REMOTE`, not `Needed::ALL`.
4. With `--json`, print and return. No notes, no totals.
5. `note_if_none`, which says why there is nothing.
6. Do the work, and collect failures instead of stopping.
7. Print the rows, then the totals with `summary`.
8. Exit with status 1 if there are problems.

## Add a command

The example is `gitter remotes`, which shows the remote of each repository. It is not part of `gitter`.

**1. Options:** `src/cli/gitter/remotes_args.rs`

```rust
use clap::Args;

#[derive(Args, Debug)]
pub struct RemotesArgs {
    /// Only the repositories that have no remote
    #[arg(long)]
    pub missing: bool,
}
```

**2. Name:** `src/cli/gitter.rs`. Add `mod remotes_args;` and `pub use remotes_args::RemotesArgs;`, and in `GitterCommand`:

```rust
    /// Show the remote of each repository
    Remotes(RemotesArgs),
```

**3. Work:** `src/cli/processor/remotes.rs`

```rust
use super::helper::{find_repos, note_if_none};
use super::report::{Columns, Mark, Report};
use crate::cli::gitter::{RemotesArgs, RepoArgs};
use crate::repository::needed::Needed;

pub async fn remotes(repo: &RepoArgs, args: &RemotesArgs) {
    let repos = find_repos(repo, false, Needed::REMOTE).await;
    note_if_none(repo, &repos);
    if repos.props.is_empty() {
        return;
    }

    let rows: Vec<_> = repos
        .props
        .iter()
        .map(|props| (props.shown_repo(), props.remotes.first()))
        .filter(|(_, remote)| !args.missing || remote.is_none())
        .collect();

    let columns = Columns::new(repo, rows.iter().map(|(path, _)| (path.as_str(), "")));
    let mut report = Report::new(repo, columns, &[Mark::Ok, Mark::Missing], false);
    for (path, remote) in &rows {
        match remote {
            Some(remote) => report.path(Mark::Ok, path, &remote.fetch_url),
            None => report.path(Mark::Missing, path, "no remote"),
        }
    }
    report.summary("All repositories have a remote.");
    if report.has_problems() {
        std::process::exit(1);
    }
}
```

It prints:

```text
missing  ./one  no remote
ok       ./two  https://example.com/two.git
1 ok, 1 missing
```

**4. Connect it:** add `mod remotes;` and `pub use remotes::remotes;` to `src/cli/processor/mod.rs`, and to the `match` in `src/main.rs`:

```rust
        GitterCommand::Remotes(args) => remotes(repo, &args).await,
```

**5. Register it.** The compiler does not remind you of these, and most tests do not either. Only a missing or new `HelpTopic` makes one fail, in `completion_tests.rs`:

| File | What to add |
| --- | --- |
| `cli/gitter/help_args.rs` | The command in `HelpTopic`, so that `gitter help remotes` works |
| `cli/gitter/command.rs` | `hide` the common options that it does not use, here `OUTPUT`. This also refuses them |
| `cli/gitter/unused.rs` | Only if it takes `--jobs`, `--dry-run` or `--json` before its name: hand them over in `merge_how`. Otherwise they are refused |
| `config/defaults.rs` | Its options in `COMMAND_DEFAULTS`, if some can have a default. See [add an option](#add-an-option) |
| `cli/gitter/defaults.rs` | Only if it has `--fetch`: its name in `FETCHING` |
| `cli/gitter/attached_values.rs`, `cli/gitter/saved.rs` | Only if it does not look for repositories: its name in `Given::read` and `NOT_SAVED` |

**6. Test and describe it.** Add `tests/integration/remotes_tests.rs`, listed in `tests/main.rs`, and add the command to the lists in `help_tests.rs`, `completion_tests.rs` and `man_tests.rs`. Then write its part of [commands](commands.md), its rows in [the list of all commands](command-list.md), and a line in the [changelog](../CHANGELOG.md) that says if it hides a Git alias.

## Add a subcommand

Use a subcommand if several actions work on the same thing, as those of `meta` do on the metafile. Otherwise prefer a command with an option. Do not go deeper than one level.

`meta` is the pattern:

```text
cli/gitter/meta_args.rs        MetaArgs      options for all of them, such as --file
                               MetaCommand   an enum with their names and help
                               Meta<Name>Args  options for each
cli/processor/meta/mod.rs      meta()        chooses, and holds what they share
cli/processor/meta/<name>.rs   <name>()      what it does
meta/                          the format of the file. It does not know about commands
```

1. Add `Meta<Name>Args` and a variant of `MetaCommand` in `meta_args.rs`, and re-export the struct in `cli/gitter.rs`. If it changes something, it has `dry_run`, and an arm in `dry_run_mut`. If it prints JSON, add it to `merge`.
2. Add `cli/processor/meta/<name>.rs`, with a function that takes `(repo, file, args)`.
3. Add it to the `match` in `meta/mod.rs`.
4. `hide` the common options that it does not use, in `command.rs`. Its defaults go in `COMMAND_DEFAULTS` as `"meta <name>"`.
5. Test it in `meta_tests.rs`, add it to `help_tests.rs`, and describe it in [metafile](metafile.md).

In the function, use what `mod.rs` offers: `load_or_fail`, `write_or_fail`, `matching` for `--filter`, `no_rows`, `fail`, `refuse` and `warn`. `refuse` is for options that do not fit together, and exits with status 2. Keep this order: refuse, load, check everything, change the data in memory, write unless it is a dry run, report. `meta/label.rs` is a good one to copy.

Without a subcommand, a command must do something harmless. `gitter meta` shows the status.

## Add an option

First decide who it is for:

| It is about | It belongs in | Position |
| --- | --- | --- |
| Which repositories, and how they are listed | `RepoArgs` | Anywhere, `global = true` |
| What is printed around commands | `OutputArgs` | Anywhere, `global = true` |
| How commands are run | `HowArgs` | Before the command or right after it, as later ones belong to the program |
| One command | Its own struct | After the command |

Prefer the last one. A common option appears in the help of every command, and each command has to use it or refuse it.

- The doc comment is the help. The first paragraph is one line without a period at the end, for `-h`. More paragraphs are full sentences, for `--help`. Man pages use the same text.
- Notes for developers are `//` comments, so that they do not get into the help.
- A switch is a `bool` that is off by default. If people may want to turn off something that is on, use `BoolChoice` with `always` and `never`.
- Let clap check values: `value_parser` for ranges and formats, `ValueEnum` for fixed words, `conflicts_with` and `requires` for combinations.
- Set `value_hint`, so that the Tab key offers files only where they make sense. For free text it is `ValueHint::Other`.
- Use `Option<T>` if it matters whether the option was given. `--plain` can so leave `--show-info` alone.
- **Defaults from the configuration:** add it to `COMMAND_DEFAULTS` unless it chooses repositories, or deletes or overwrites something. If it could run a program or choose a file, refuse it in the local file, in `refuse_unsafe_defaults`.

[Architecture](architecture.md#common-changes) lists the steps for placeholders and filters.

## Output and messages

- Print with `println!` and `eprintln!` of this crate, which take the color out where it is not wanted. If standard output cannot be written, for example because the disk is full, `println!` ends the commands that still run, and exits with a message and status 1. Those of the standard library and of `anstream` panic. Always build text with color, and never check for a terminal yourself.
- Take colors from `STYLE`, and add a new one to `Palette`.
- Rows about repositories go through `Report`. If you need a new state, add a `Mark` with its word, its color, and whether it is a problem.
- Align with `display_width` and `padding`, never with `len` or `{:<10}`. Follow `--align never`.
- People see `./libs/api`, from `shown_repo` or `shown_path`. Commands and JSON get `libs/api`, from `repo` or `json_path`.
- Print text that comes from files or repositories of others with `show_controls`, or `one_line` if it must stay on one line, so that it cannot control the terminal. For the details of a repository, `Properties::shown` does that.
- JSON is built with `serde_json`. An unknown value is `null`, not an empty text or a missing field. Nothing found is `[]`.

| Kind | How | Looks like |
| --- | --- | --- |
| Error | `print_error!` | `error: cannot read script x.sh: No such file or directory` |
| Warning | `print_warn!` | `warning: libs/api has no commits, so its age is unknown` |
| Tip | `tip`, at the end of one of them | `  tip: overwrite it with --force` |
| Note | `eprintln!` | `No repositories match the filter (12 found).` |

- Errors, warnings and tips start with a small letter and have no period at the end. Notes are sentences.
- Say what is wrong and with what: `cannot read <FILE>: <reason>`. Get the reason of an `io::Error` from `reason`, which leaves out the error number.
- Put commands and options that can be typed in backticks, except options in the middle of a sentence, such as --filter.
- Use simple words, and the same word for the same thing: repository, metafile, workspace, label.
- Count correctly: `1 repository`, `2 repositories`.

## Errors

- Code outside `cli` must return `Result<T, String>` with a finished message, or `Option` if there is nothing to explain. The command decides if that is an error, a warning or a row. A few older functions, such as `open_directory`, exit on their own. Do not add more.
- Only processors and the parsing in `cli/gitter` exit, and `println!` if it cannot print. After an error, use status 1 for the work and 2 for the command line.
- A problem with one repository is a row with `Mark::Failed`, not the end.
- Do not use `unwrap` outside tests, except for a fixed `Regex::new`. Use `expect` only for what cannot happen, with the reason as its text: `.expect("a command of gitter")`. Anything that depends on files, Git or the user can happen.
- Repositories can be odd: no commits, a detached `HEAD`, bare, no remote, names that are not UTF-8. Functions in `repository/helper` return an empty value for these, and do not panic.
- Do not swallow an error that changes the result. A metafile that cannot be read is an error, not an empty one.

## Safety

`gitter` works with repositories, metafiles and configuration files that other people wrote.

- A value must never become code. Use `render_shell` or `render_shell_args` for text that a shell evaluates.
- Start programs with a list of arguments, from `helper/command.rs`. Never build a line for `sh -c`.
- Put `--` before values that could start with a hyphen, or refuse them, as `Metadata::validate` does.
- Never run something, or take a setting, from a repository that was found.
- Paths from a metafile must stay in the workspace.
- `unsafe` needs a `// SAFETY:` comment, and a reason why nothing else works.

A change to any of these needs a test in `tests/integration/security_tests.rs`. [Values never become code](architecture.md#values-never-become-code) explains how it works.

## Rust style

`cargo xtask check` decides about formatting and Clippy. Beyond that:

- **Names:** functions are verbs or what they return (`find_repos`, `shown_repo`), structs of options end in `Args`, functions in `repository/helper` start with `get_`, and yes-or-no functions read like it (`has_problems`, `is_ignored`).
- **Comments** say why, not what. Public functions that are not obvious get a `///` with what a caller must know. An example often says more than a sentence.
- **Imports** are one block at the top, without empty lines. Import `crate::println` where you print.
- Pass `&RepoArgs` and the like on, instead of single fields, but only inside `cli`.
- Prefer `let ... else` and early returns to nested blocks. Prefer iterators for turning lists into others, and loops for doing things.
- Name a value that appears twice, or that needs an explanation, with a `const` near its use.
- Do not add a function, option or type for later. Add it when something needs it.
- **Dependencies:** prefer the standard library and what is there. For a new one, say in the pull request why it is worth it, and turn off features that are not used.
- Keep moving code and changing what it does in separate commits. A `refactor:` does not change behavior.

## Tests

Tests run the real program on real repositories, in `tests/integration`, with a file for each command or topic.

- Use the helpers of `tests/support`: `temp_dir`, `init`, `git`, `gitter_command`, `outcome`. They keep the settings of your computer out of the test. New tests make repositories of their own in `temp_dir`, and do not depend on those in `.local`.
- The name of a test says what is true: `tidy_deletes_only_what_is_merged_and_only_if_asked_to`.
- Check the exit status, standard output and standard error, and the whole text where you can.
- Test what must not happen as well: nothing written in a dry run, nothing deleted without the option.
- Use unit tests, in the same file as the code, only for pure functions with many cases, such as quoting or reading times.
- A test must not need the network, or a time or name of this computer. Skip it if a shell is not installed.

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

## Checklist

For the author, before the pull request, and for the reviewer:

- [ ] It follows the [ideas of the command line](#the-command-line): nothing is ignored, deleting is asked for, and names match those that exist.
- [ ] Code is [where it belongs](#where-code-belongs), and nothing outside `cli` uses `cli`.
- [ ] It uses `find_repos`, `run_per_repo` and `Report` instead of its own versions.
- [ ] Only the needed details are read.
- [ ] A new command or option is [registered](#add-a-command) in the help, the hidden options and the defaults.
- [ ] Results are on standard output, the rest on standard error, and the exit status is right.
- [ ] Text from others cannot become code, an option or a control character.
- [ ] No `unwrap`, and it works for a repository without commits, without a remote, and with a detached `HEAD`.
- [ ] There are tests, also for what must not happen.
- [ ] `docs` and the changelog are up to date.
- [ ] `cargo xtask check` passes.
