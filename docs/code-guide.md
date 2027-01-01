[Usage guide](README.md)

# Code guide

The rules for new code in `gitter`, and for reviews. [Architecture](architecture.md) explains how the parts work together and where code belongs, and [extend gitter](extending.md) the steps to add something.

**Must** means that a pull request needs a reason to do otherwise. **Prefer** leaves room for judgment. If the code and this guide disagree, fix one of them in the same pull request.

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

Adding is fine, so prefer it to changing. Renaming or removing breaks scripts. It is allowed while the version is `0.y.z`, but needs a reason, and `**Breaking:**` in the [changelog](../CHANGELOG.md) with what to do instead. The old name of a command can [keep working](extending.md#replace-or-rename-a-command) with a warning. Text for people may change at any time.

## Files and modules

A file has one topic, and a module hides how it works. People should find a file by its name, and understand it without reading the others.

**Before you write a module**, answer these:

1. **What is it for?** One sentence without "and", or it is two modules. It becomes the `//!` line at the top, if the file name does not say it all.
2. **What do others need from it?** Prefer one or two functions, and the types that they return.
3. **What does it need?** Pass it in. With a `&Repository` or `&Path`, it can be used and tested anywhere, with a `&Search` only by what is above `contract.rs`.
4. **What may it depend on?** See [who may use whom](architecture.md#who-may-use-whom). If two modules need each other, move what both need to a third, or make them one.

Keep code that decides apart from code that reads or prints: `State` in `repository/finished.rs` says what a branch is, and `commands/tidy.rs` turns it into a row.

**Where to put it:**

| What you have | Where it goes |
| --- | --- |
| A command | `commands/<command>.rs`, with one public function of the same name. With subcommands or several parts, a directory |
| Its options | `cli/args/<command>_args.rs`, one struct with a name that ends in `Args` |
| A detail of a repository | `repository/helper/get_<detail>.rs`, with a function that starts with `get_` too |
| A function that only one file uses | In that file, private |
| A function that a second file needs | Where its topic is, or in a file named after what it does |

- Name a file after its topic or main function: `finished.rs`, `find_repos.rs`. Do not make a `utils.rs`, `common.rs` or `types.rs`: everything fits in there, and nobody finds it again.
- Prefer files below 250 lines. In a longer one, look for a second topic instead of cutting it in half. A table such as `holder.rs` may be long. Do not split so far that one has to read five files to follow one thing.
- Make a directory if a topic has parts of its own, as `workspace/filter` has. Others only see its `mod.rs`, which lists the files, re-exports, and may have what the parts share. Use `<name>/mod.rs`, not `<name>.rs` next to a directory, and do not go deeper than three directories below `src`.

**What others can see:**

- Start private. Use `pub(super)` for the files of the same module, and `pub` for others.
- List files with `mod`, and offer single names with `pub use`. Use `pub mod` if others need many names, or if the file name makes the call clearer, as in `store::load`. Each name has one path.
- Write out names instead of `use module::*`. Only unit tests use `super::*`.
- Fields are `pub` in a struct that only holds data. If some values would be wrong, keep them private and offer a function that checks, as for `Filter`.

**Inside a file**, from top to bottom: `//!`, the list of files in `mod.rs`, imports in one block, constants and types that the public functions use, public functions with the most important first, private functions in the order of their use, unit tests. Code for one system stays in one place, with the same functions for all, as in `program/stop.rs`.

**To move or split code**, make a `refactor:` commit of its own, which does not change what the code does. Tests in `tests/integration` must pass without a change. Change all uses at once instead of keeping the old path.

## Output and messages

- **Printing:** use `println!` and `eprintln!` of this crate, and import `crate::println`. They take the color out where it is not wanted, so always build text with color, and never check for a terminal yourself. If the output cannot be written, `println!` ends `gitter` properly, while those of the standard library and of `anstream` panic.
- **Progress** goes through `show_progress`. What writes to the terminal without these macros, such as the output of a command, calls `status_line::clear` first.
- **Colors** come from `STYLE`. Add a new one to `Palette`. Only the progress bar mixes its own.
- **Lines and symbols** that are not ASCII need a plain version for `unicode = false`. Ask `allows_unicode`, as `tree.rs` does. Messages use only ASCII.
- **Rows** about repositories go through `Report`. For a new state, add a `Mark` with its word, its color, and whether it is a problem.
- **Columns:** align with `display_width` and `padding`, never with `len` or `{:<10}`. Follow `--align never`.
- **Addresses** have no passwords when they are saved or printed, also in JSON. Only commands and filters get the real one.
- **Paths:** people see `./libs/api`, from `shown_repo` or `shown_path`. Commands and JSON get `libs/api`, from `repo` or `json_path`.
- **Text of others**, from files or repositories, must not control the terminal. [Real values and shown values](architecture.md#real-values-and-shown-values) lists what to use. `one_line` also keeps it on one line.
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
- **Who may exit:** only `main.rs`, the parsing in `cli`, `help` through clap, `println!` if it cannot print, and `program/stop.rs` after a signal.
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
- **Stopping:** start every program that can take a while with `run_parallel` or `start` of `program`, so that no other command starts and `gitter` waits for it once it is stopped. Keep what `start` returns until the program has ended. Give it a process group of its own only with a time limit: it could not ask for a password then.

## Safety

`gitter` works with repositories, metafiles and configuration files that other people wrote. A change to any of these rules needs a test in `tests/integration/security_tests.rs`.

- **A value must never become code.** Use `render_shell` or `render_shell_args` for text that a shell evaluates. See [how it works](architecture.md#values-never-become-code).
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

Tests run the real program on real repositories, in `tests/integration`, with a file for each command or topic. Unit tests, in the file of the code, are only for pure functions with many cases, such as quoting or reading times. [Extend gitter](extending.md#8-test-it) has an example.

- **Setup:** use the helpers of `tests/support`: `temp_dir`, `init`, `git`, `gitter_command`, `outcome`. They keep the settings of your computer out of the test. New tests make their own repositories in `temp_dir`, and do not depend on those in `.local`. Scripts that tests run are in `tests/scripts`.
- **Name:** what is true, such as `tidy_deletes_only_what_is_merged_and_only_if_asked_to`.
- **Check** the exit status, standard output and standard error, and the whole text where you can. Write down the result that you expect, and do not compute it the way the code does.
- **Also test what must not happen:** nothing written in a dry run, nothing deleted without the option.
- **A fix** comes with a test that fails without it. Try that once.
- **Odd repositories** need tests too: no commits, no remote, bare, a detached `HEAD`, one that cannot be opened.
- **Any computer:** a test must not need the network, or a time or name of this computer. Skip it if a shell is not installed.
- **A busy computer:** even `echo` can take longer than a second. Wait for what should happen, as `written_after` in `progress_tests.rs` does, instead of sleeping for as long as it usually takes. For `--timeout`, use `with_time_limit` of `tests/support`.

## Checklist

For the author, before the pull request, and for the reviewer:

- [ ] It follows the [ideas of the command line](#the-command-line): nothing is ignored, deleting is asked for, it never waits for an answer, it can be run again, and names match those that exist.
- [ ] It breaks nothing that [must stay the same](#what-must-stay-the-same), or the changelog says so with `**Breaking:**`.
- [ ] Results are on standard output, the rest on standard error, and the exit status is right.
- [ ] Code is [where it belongs](architecture.md#modules), and uses only what is below it.
- [ ] Each new file has [one topic](#files-and-modules) and a name that says it, and only what others need is `pub`.
- [ ] It returns a `Plan` instead of searching or running by itself, prints rows with `Report`, and reads only the needed details.
- [ ] A new command or option is [registered](extending.md#7-register-it) in the help, the hidden options and the defaults.
- [ ] Text from others cannot become code, an option or a control character.
- [ ] It works for a repository without commits, without a remote, and with a detached `HEAD`.
- [ ] No `unwrap`, and each `unsafe`, `expect` and `#[expect(...)]` says why.
- [ ] A new dependency is worth it, and `Cargo.lock` is not in the commit.
- [ ] There are tests, also for what must not happen. A fix has one that failed before.
- [ ] `docs` and the changelog are up to date, and `cargo xtask check` passes.

## Where the rules come from

Most rules come from this project. These are good to read if one is missing here. If they disagree with this guide, the guide counts.

- **The command line:** [Command Line Interface Guidelines](https://clig.dev/), [NO_COLOR](https://no-color.org/). Two rules differ on purpose. `gitter pull` runs an unknown word as another command, as that is what `gitter` is for. And before something dangerous, `gitter` does not ask, but shows it and needs an option.
- **Rust:** [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/checklist.html), [Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/guidelines/checklist/), [To panic or not to panic](https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html)
- **Calling Git:** [gitcli](https://git-scm.com/docs/gitcli), and the part about security in [git](https://git-scm.com/docs/git)
- **Dependencies:** [RustSec](https://rustsec.org/), [the Cargo book](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html)
- **Versions and changes:** [Semantic Versioning](https://semver.org/), [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
