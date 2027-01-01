# Changelog

What changed in each version of `gitter`, newest first.

`gitter` runs the same command in many Git projects ("repositories") at once. Items marked **Breaking** may mean you have to change how you use it.

## [Unreleased]

## [0.8.0] - 2027-01-01

More ways to find projects, such as by file, tag or local branch, results that are grouped or left out if empty, and a progress bar for what takes longer.

### New

- `has:` finds projects with a file or directory: `gitter exec -f 'has:Cargo.toml' cargo test`, or `gitter ls -f '!has:LICENSE'` for those without one. See [how](docs/filters.md#by-file).
- `--group` prints each different result of a command once, below the projects that gave it: `gitter --group exec cat VERSION`. See [how](docs/running.md#compare-the-results).
- `{_remote:w_}` is the web page that belongs to the remote, also for SSH addresses: `gitter -f 'name:api' exec open '{_remote:w_}'`. It is a guess that fits GitHub, GitLab and many others. `gitter ls --long` and `--json` show it too. See [how](docs/placeholders.md#the-web-page).
- `fetched:` and `{_fetched:r_}` say how long ago the last fetch was, and so how old the numbers of `behind:` are: `gitter -j8 -f '!fetched:<7d' fetch`. Git does not always know this. See [more](docs/filters.md#when-was-the-last-fetch).
- `{_changes_}` is the number of files with uncommitted changes. You can filter and sort by it: `gitter ls -f 'changes:>20' -s changes`. `gitter ls --long` and `--json` show it too.
- `shallow:` finds shallow clones: `gitter -f 'shallow:' fetch --unshallow` gets the rest of their history.
- `user:` finds projects by the name or email that Git would use for a new commit: `gitter ls -f 'path:work/ && !user:ada@example.com'` shows where it is the wrong one.
- `tag:` finds projects that have a tag on the current commit, and `{_tag:n_}` shows it. `tags:` looks at all tags: `gitter ls -f '!tags:v1.2.0'` finds the projects in which that one is missing. See [the differences](docs/filters.md#by-tag-and-release).
- `branches:` finds projects that have a local branch, also if they are not on it: `gitter -f 'branches:feature/login' switch feature/login`. `branch:` still means the current one.
- `{_release_}` is the latest tag in the history, and `{_unreleased_}` the number of commits after it. `gitter ls -f 'unreleased:' -s unreleased` lists what is due for a release, and `release:v1.+` finds projects that are still on version 1. `gitter ls --long` and `--json` show them too. See [how](docs/placeholders.md#tags-and-releases).
- `{_default_}` is the default branch of the remote, so one command works for both `main` and `master`: `gitter switch '{_default_}'`. The filter `default:` finds projects that are on it, and `gitter ls -f '!default:'` the others. `gitter ls --long` and `--json` show it too. See [how](docs/placeholders.md#the-default-branch).
- `--hide-empty` leaves out the projects in which a command succeeded and printed nothing: `gitter --hide-empty log --oneline --since=1.week`. The last line says how many. See [how](docs/running.md#hide-empty-results).
- `--ok-status` names exit statuses that are no failure: `gitter --ok-status 1 grep -n TODO` no longer reports the projects in which `git grep` finds nothing, but still those with a real error. See [how](docs/running.md#a-status-can-be-an-answer).
- `gitter meta sync --update-urls` gives existing clones the addresses from the metafile, for example after a server got another name. Look at it with `--dry-run` first. See [how](docs/metafile.md#update-addresses).
- `--jobs`, `--timeout`, `--group`, `--hide-empty` and `--fetch` show a progress bar in a terminal if they take longer than a second: `|███████▌           |  40%  16/40 done, waiting for ./libs/api`. Its color goes from red to green. It stays at the bottom while results appear above it, and disappears at the end. Files, pipes and `--json` do not get it. See [more](docs/running.md#progress).
- `unicode = false` below `[display]` in a configuration file makes `gitter` draw trees and the progress bar with plain ASCII, for terminals that lack the other characters. It works in both files. See [how](docs/configuration.md#without-unicode).
- `gitter tidy` recognizes branches that look squash-merged or rebased: it says so, instead of `not merged`. With `--squashed`, it selects them too, and `gitter tidy --squashed --delete` deletes them. See [how](docs/running.md#squash-merges).

### Changed

- **Breaking:** `dirty:` and `bare:` refuse a value, such as `dirty:no`, with status 2. They ignored it, so that one found the projects with changes. Use `!dirty:` for those without.

### Fixed

- `active:` is no longer wrong by an hour if the clocks were changed since the commit.
- A filter with more than one `active:` warns only once about a project without commits.
- `gitter meta status` and `sync` no longer report a wrong remote if the recorded address is the one in the configuration of the project, but Git replaces it because of `url.<base>.insteadOf`.

## [0.7.0] - 2026-12-30

Commands can have defaults of their own, passwords in addresses are no longer saved or shown, and `gitter` copes better with projects and directories that it cannot open.

### New

- Commands can have defaults of their own in the [configuration file](docs/configuration.md#defaults-for-one-command): `tree = true` below `[defaults.list]`, or `jobs = 8` below `[defaults.git]`. `gitter help config` shows what each command can have. Only `gitter` gets these options, never the commands that it runs in your projects. `fetch = true`, and the `file` of `meta`, only work in your own file: in `.gitter/config.toml`, which can come from someone else, they are errors.
- `--no-defaults` ignores all defaults from the configuration files, for example in scripts.
- `gitter run --check` looks for mistakes in both configuration files, also in the saved commands, and lists all of them. It runs nothing, and exits with status 1 if there are any. See [how](docs/configuration.md#check-your-files).
- `gitter meta add -` records many repositories at once, from a list with one address on each line and an optional path after it. If a line is wrong, it records nothing and shows all wrong lines. See [how](docs/metafile.md#add-many-repositories), and [how to clone a whole organization](docs/recipes.md#clone-all-repositories-of-an-organization).
- `gitter meta sync` can make smaller clones: `--filter-blobs` gets the contents of old files only when they are needed, and `--depth 1` gets only the last commit of each branch. To choose for one project, write `clone = "blobless"` or `clone = "shallow"` in the metafile. Older versions of `gitter` cannot read a metafile with `clone`; without it, nothing changes. See [how](docs/metafile.md#smaller-clones).

### Changed

- **Breaking:** a metafile with control characters in a `path`, `url` or `branch` is refused. They could clear your screen or hide text, and no real address needs them.
- **Breaking:** `gitter meta label` and `unlabel` without projects, or with both projects and `--filter`, exit with status 2 instead of 1, like other wrong options. So does `gitter meta add -` with `--name` or `--clone`.
- **Breaking:** a wrong `--filter` or `--sort` is reported before other problems, such as a directory, script or metafile that cannot be read. If there are two such problems, `gitter` exits with status 2 instead of 1. Nothing changes if these options are right.
- **Breaking:** `gitter man` writes pages only with `--write`: use `gitter man --write ~/.local/share/man/man1` instead of `gitter man ~/.local/share/man/man1`. It lists what it writes, and `--dry-run` shows it before. It replaces pages that differ, such as those of an older version, only with `--force`. See [how](docs/getting-started.md#man-pages).
- **Breaking:** addresses in `gitter list --json`, `gitter meta --json` and `gitter meta list --json`, and the `command` in the results of `--json`, no longer have passwords. For `https`, they do not have the name before the `@` either.
- `gitter meta list --json` also has `clone`, which is `null` unless the metafile sets it.
- **Breaking:** `ignore-global` in `.gitter/config.toml` now belongs below `[local.config]`, no longer at the top of the file. In your own file, `gitter` does not read this section.
- `gitter list` and `gitter tidy` with `--failed` and `--fetch` fetch only in the projects in which the last command failed, no longer in all. With `--fetch`, a wrong `--sort` is now an error before anything is fetched.
- `--fetch` with a `--filter` such as `name:api` or `dirty:` fetches only in the projects that match, so it is faster and does not warn about others. With `behind:` and others that fetching can change, it still fetches in all.
- `--fetch` says `Fetching in 12 repositories ...` before it starts, instead of showing nothing for a while. This goes to standard error, and `--json` leaves it out.
- `gitter run --init` and `gitter run --init --local` create files that name every possible setting. None is commented out: those that are set have the usual values, and comments name the others. A new local file has the usual defaults, which come before your own: delete the lines that your own file should decide.
- `gitter bash`, and `gitter b`, are deprecated: use `gitter exec bash -c '<CODE>'`, which does the same and works [with other shells](docs/running.md#shell-code) too. The old form still works, also in saved commands, but prints a warning and is no longer in the help.

### Fixed

- `gitter --version` and `--help`, also after the name of a command, work if a configuration file has a mistake. They stopped with `invalid configuration`.
- Passwords and tokens in addresses, such as `https://user:token@example.com/api.git`, are no longer saved in the metafile or shown. `gitter meta dump` and `gitter meta add` recorded them, and a metafile is often shared. **If yours has one, run `gitter meta dump` to remove it, and change the password if other people can read the file or its Git history.** Commands in your projects still get the whole address. `gitter meta add` refuses an address if it cannot tell a password from the path. To clone private projects with `gitter meta sync`, use a credential helper or SSH. See [how](docs/metafile.md#passwords).
- A configuration file from someone else can no longer clear your screen or hide text with control characters: errors and the list of `gitter run` show them as text, such as `\u{1b}`.
- A project from someone else can no longer clear your screen or hide text either: control characters in names, commit messages and addresses are shown as text. Commands and `--json` still get the real ones.
- `gitter meta dump` skips a project whose path, address or branch the metafile cannot have, and says why. It recorded them, and then could not read the file any more. On Linux and macOS, it recorded a directory named `a\b` as `a/b`: `gitter meta dump --prune` removes such an entry.
- On Linux, `gitter` no longer crashes if a directory has a name that is not valid UTF-8, and commands also run in such projects. It does not crash either if `/` itself is a project.
- `gitter` also finds projects that an older version of Git cloned with `--filter`. It left them out without a word.
- `gitter` recognizes a Git directory in the same way as Git: it needs `HEAD`, `objects` and `refs`. A "bare" project without a `config` file was left out.
- Projects that `gitter` cannot open, for example because `.git/config` is damaged, are no longer left out without a word. `gitter list` warns about them. Commands that run in each project, and `gitter tidy`, count them as failed and exit with status 1. With `--filter`, nothing runs in them, and there is a warning. See [how](docs/running.md#repositories-that-cannot-be-opened).
- `gitter meta dump --replace` no longer removes such projects from the metafile. `gitter meta status` called them `missing`, and `gitter meta sync` said that they are not a Git repository. Both now show the reason.
- On Windows, `gitter meta status` no longer lists recorded projects as `untracked` if they are in a directory of the workspace, such as `libs/api`.
- `gitter` warns about directories that it cannot open, for example because they belong to another user. It left out the projects in them without a word. To leave out such a directory, name it in `.gitterignore`. The same goes for a project whose `.git` it cannot open. If the workspace itself cannot be opened, `gitter` stops with status 1. See [more](docs/running.md#directories-that-cannot-be-opened).
- `gitter meta dump` with `--prune` or `--replace` no longer removes projects from the metafile if they are in a directory that it cannot open.
- On Linux and macOS, nothing goes on after you stop `gitter` with Ctrl-C or `kill`. It waits for its commands, such as `cargo test` or `git clone`, and for the programs that they started, and forces those that do not end in time. Press Ctrl-C again if you do not want to wait. After `kill`, commands went on without `--timeout`, and after Ctrl-C those that ignore it. Only `kill -9` still leaves them running. Where `gitter` may not see which programs run, as in some sandboxes, it stops only the commands themselves, and warns. See [more](docs/running.md#stop-gitter).
- The metafile is no longer lost if `gitter` is stopped while it writes it, or if the disk is full: it is either the old one or the new one. For this, `gitter` must be allowed to create files in the directory of the metafile.
- If `gitter` crashes on one project, for example because a library cannot handle it, it reports that project as failed and goes on with the others. It ended at once, and showed none of them.
- Messages of `gitter man`, `gitter meta sync` and `gitter tidy` no longer end with a number such as `(os error 2)`, and the last two say if Git cannot be started.
- If output cannot be written, for example because the disk is full, `gitter` says so and exits with status 1. It ended with a crash report, and commands in other projects went on.
- If a command moves or deletes the workspace itself, `gitter` still lists the failures at the end. It stopped with `cannot open directory`.

## [0.6.1] - 2026-12-29

You can now read about `gitter` and its commands with `man`.

### New

- `gitter man` generates man pages: `gitter man ~/.local/share/man/man1` writes one for each command, and then `man gitter` and `man gitter-list` show them. See [how](docs/getting-started.md#man-pages). If you have a Git alias called `man`, write `gitter git man`. If you saved the completions in a file, create it again, so that the Tab key offers `man` too.

## [0.6.0] - 2026-12-29

You can now find work that you have not pushed, group your projects with labels, save the commands that you use often, and delete branches that are merged. After a failure, you can run a command again only where it failed. Slow servers no longer hold everything up, and other programs can use the results of a command. If you have a `.gitterignore` file, set defaults with variables, or run `gitter git --json`, read the lines marked **Breaking**.

### New

- `unpushed:` finds projects with commits that are on no remote, also on a branch that was never pushed: `gitter ls -f 'unpushed:'`. `{_unpushed_}` shows how many, `--sort unpushed` sorts by it, and `gitter list --long` and `--json` have it too.
- `upstream:` finds projects by the upstream of the current branch. `upstream:gone` means that it was deleted, often after a merge.
- Labels group projects in the metafile: `gitter meta label backend libs/api apps/server`, and then `gitter -f 'label:backend' pull`. Separate several labels with commas: `gitter meta label backend,daily libs/api`. `gitter meta unlabel` takes them away, `gitter meta add --label` sets them at once, and `{_labels_}` shows them. Older versions of `gitter` cannot read a metafile with labels; without labels, nothing changes.
- `gitter --json` prints the results of a command for other programs, with the output and exit status for each project: `gitter --json rev-parse HEAD`. It also works before `list` and `meta`.
- `--timeout` stops a command that takes too long, with the programs it started, and goes on with the other projects: `gitter --timeout 30s fetch`.
- `gitter ls --fetch` and `gitter meta --fetch` run `git fetch` in all projects first, so that they compare with what the remotes have now: `gitter ls --fetch -f 'behind:'`.
- `gitter run` runs commands that you saved under a name, with their options and filter, and lists them without a name. `-v` shows the full command behind each. Save them in `~/.config/gitter/config.toml`; see [how](docs/configuration.md#saved-commands). If you have a Git alias called `run`, write `gitter git run`. The Tab key offers the names in all five shells, once you have created the completions again.
- `--failed` runs a command only where the last one failed or was skipped: `gitter --failed pull`. `gitter ls --failed` lists those projects.
- `gitter tidy` shows local branches that are merged into the default branch of the remote, and `gitter tidy --delete` deletes them. Branches with commits that are not merged are never deleted, nor those that are checked out. If you have a Git alias called `tidy`, write `gitter git tidy`.
- `--worktrees` also finds linked worktrees, from `git worktree add`: `gitter ls --worktrees`. The filter `worktree:` and `{_worktree_}` tell which project they belong to, and `gitter list --json` has `worktree_of`.
- The [configuration file](docs/configuration.md) can also set your own defaults, for `max-depth`, `sort`, `info-template` and `align`. `gitter run --init` creates it with all defaults, and `gitter help config` shows where it is and what it can have.
- A workspace can have its own configuration, in `.gitter/config.toml`. `gitter run --init --local` creates it with examples. `gitter` reads it in the current directory, and it comes before your own file. What it does not set comes from your own file, unless it says `ignore-global = true`, or for one section `ignore-global = ["defaults"]`. Look at it before you use `gitter run` in a directory from someone else.

### Changed

- **Breaking:** The variables `GITTER_MAX_DEPTH`, `GITTER_INFO_TEMPLATE`, `GITTER_SORT` and `GITTER_ALIGN` no longer do anything. Put your defaults in the [configuration file](docs/configuration.md#defaults) instead: `sort = "name"` below `[defaults]`.
- **Breaking:** `.gitterignore` files now work like `.gitignore`, with `**`, `?`, `[a-z]` and `!` to bring a project back. A name without `/`, such as `legacy` or `old*`, now ignores directories at any depth: write `/legacy` for only the one next to the file. `parent/*` no longer ignores `parent` itself. A pattern that is not valid is an error. See [how it works](docs/filters.md#ignore-repositories).
- `gitter meta remove` also takes absolute paths, as `gitter meta label` does.
- **Breaking:** `--json` right after `gitter git` is an option of `gitter` now. To pass it to Git, write `gitter git -- --json`.

### Fixed

- In zsh, the Tab key also completes what comes after a command, such as `gitter meta la` or `gitter tidy --d`. Create the completion file again to get this: `gitter completion zsh > ~/.zfunc/_gitter`.
- `gitter help completions` gives steps that work in every shell. Its command for PowerShell broke a profile that already had something in it. Use the line that it shows now.
- `--max-depth` also counts for bare repositories. They were found one level too deep: `gitter -d1 ls` listed `mirrors/api.git`.

## [0.5.0] - 2026-12-28

You can now see your projects as a tree, spot the ones with uncommitted changes at a glance, and set your own defaults. `gitter` also stops at mistakes that it used to ignore, before it runs anything in the wrong projects. If you use `gitter` in scripts or aliases, read the lines marked **Breaking** first.

### New

- Set your own defaults with the variables `GITTER_MAX_DEPTH`, `GITTER_INFO_TEMPLATE`, `GITTER_SORT` and `GITTER_ALIGN`.
- `gitter list --tree` shows your projects as a tree, below the folders that contain them.
- The [usage guide](docs/README.md) has a page for each topic, and new ones with recipes for common tasks and help if something does not work.

### Changed

- **Breaking:** Paths of projects below the current folder start with `./`, such as `./libs/api`. So you can tell them from the current folder itself, which is shown by its name alone if it is a project. Commands, scripts and `--json` still get `libs/api`. If a script reads the text output, use `--json` or `--plain`.
- **Breaking:** The line about each project shows `dirty` after the path if there are uncommitted changes. It no longer shows `bare`. To choose what it shows, set `GITTER_INFO_TEMPLATE`.
- `gitter --plain`, `-i never` and `gitter meta` no longer collect details that they do not show.
- If the current folder is a project itself, it comes first, and commands run in it first. With `--sort` or `--reverse`, it is sorted like the others.
- **Breaking:** An empty filter or sort order is an error. `gitter -f "$FILTER" pull` ran in every project if `FILTER` had no value.
- **Breaking:** Options that a command does not use are errors, instead of being ignored. For example, `gitter -f name:api meta remove web` removed `web` anyway, and `gitter ls --json` ignored `--info-template` and `--align`. If an alias passes such options, use the new `GITTER_` variables instead.
- **Breaking:** An option before the command that neither `gitter` nor Git knows is an error. Git printed its usage text for each project. `gitter git --new-option log` still passes everything to Git.
- **Breaking:** An unknown option after `gitter bash` is an error, as after `gitter exec`. `gitter bash --dryrun 'rm x'` gave `--dryrun rm x` to Bash.
- **Breaking:** A word after a help topic, as in `gitter help filters foo`, is an error.
- **Breaking:** The exit status for an invalid filter or sort order is 2, as for other wrong options, and not 1.
- Filters and `.gitterignore` files also take paths that start with `./`, as they are shown.
- `gitter meta --json` shows the status as JSON, and `gitter -j8 meta sync` works like `gitter meta sync -j8`.
- `gitter -c color.ui=never log` tells you how to use `-c` of Git: `gitter -- -c color.ui=never log`.
- `-h` is short now, and `--help` and `gitter help list` have all details.
- `--color` also applies to the help and to error messages about options.
- **Breaking:** To install the latest code with Cargo, add the name of the package at the end: `cargo install --git https://github.com/eendroroy/gitter-rs gitter-rs`. Without it, Cargo now stops and asks for the name.

## [0.4.0] - 2026-12-28

You can now run commands in several projects at once, sort by time or size, and see every detail of a project. `gitter meta`, which keeps a list of your projects in a file so you can download them all again later, and the output are clearer too. If you use `gitter` in scripts, read the lines marked **Breaking** first.

### New

- Type just `gitter meta` to see how your projects compare with the list.
- `gitter meta list --json` gives the list in a form that other programs can read.
- `gitter list --json` gives the time of the last commit as `timestamp`, in seconds since 1970, and the size of the project as `size_bytes`.
- `gitter meta status --json` has a `reason` when a project has no remote (`no-remote`), no branch (`detached`) or no commits (`no-commits`).
- `{_repo_}` stands for a project's folder and name together, such as `libs/api`.
- `--jobs` runs a command in several projects at once, which saves time with slow ones: `gitter -j8 fetch`. The results still come in the same order, and are not mixed up.
- `gitter script` can pass arguments to the script. Put them after `--`: `gitter script task.sh -- first second`.
- `gitter list --long` shows all details of each project, such as its remotes, unpushed commits, contributors and lines of code, on several lines. `-l` is short for it.
- `gitter list --json` gives the number of contributors, and the lines of code in each language.
- `--plain` prints only what the commands print, for example to pass it on to another program. It is short for `-i never -c never`.
- `--fail-fast` stops after the first project where a command fails, and says how many were skipped.
- `--sort` takes short names such as `time`, `size` or `commits`: `gitter ls --sort time --reverse` shows the latest work first.
- If you mistype a command or an option, as in `gitter lst`, `gitter` suggests the right one. Before, it ran `git lst` in every project. If your Git has a command or alias with that name, it still runs.
- `gitter help` explains commands too: `gitter help list`.
- In your shell, the Tab key completes the names for `--sort`, and in Fish also the topics of `gitter help`.
- `--color` turns the colors of `gitter`'s own text on (`always`) or off (`never`).

### Changed

- **Breaking:** In `gitter script`, `--` can no longer stand before the name of the script, because what follows it now goes to the script. Instead of `gitter script -S bash -- task.sh`, write `gitter script -S bash task.sh`.
- **Breaking:** A `--sort` that is neither a placeholder nor a known name, such as `--sort foo`, is an error. Before, it was ignored.
- **Breaking:** `gitter meta dump`, which saves the projects it finds to the list, no longer forgets the ones it doesn't find. To start the list afresh, as it did before, add `--replace`.
- **Breaking:** The output is tidier: one line per project in neat columns, with a total at the end. If you have a script that reads the old text, it needs an update.
- `gitter meta dump` tells you everything it added, updated or removed.
- **Breaking:** In `gitter meta status --json`, `actual` is `null` when a project has no remote or no branch. Before, it was empty or said `detached`. Projects that are not in your list have the same fields as the others.
- The totals of `gitter meta` always come in the same order.
- If there is no list yet, the error message tells you how to create one.
- **Breaking:** Error messages start with `error:` and warnings with `warning:`, instead of `ERR:` and `WARN:`. They are easier to understand, and many tell you what to do next.
- If no project is found, or none matches your filter, `gitter` says so. Before, it printed nothing.
- `--sort` compares numbers, sizes and dates by their value, so 9 comes before 10. Before, it compared them as text.
- If you mistype a placeholder in `--info-template` or `--sort`, `gitter` warns you.
- **Breaking:** The line about each project is easier to read: it has a column for the name, branch, commit, age, author and `bare`. For the old layout, use `-t '{_path:r_}{_name_} {_bare_} on {_branch:n_} [{_hash:8_}] by {_author:n_} {_time:r_}'`. If a script reads the output of `gitter list`, use `--json`, which does not change with the layout.
- **Breaking:** In that line, a missing detail is shown as `-`, also if you choose the layout with `--info-template`. A project without commits says `no commits` instead of `detached`. The commands you run still get the same values as before.
- If you put more than one space between two details in `--info-template`, they are kept.
- **Breaking:** When a command fails in some projects, the end of the output lists them in neat rows, with a total such as `4 ok, 2 failed`. Before, each had a long line starting with `ERR:  Command failed in`.
- **Breaking:** An empty line separates the projects when you run a command in all of them. To get only what the commands print, use `--plain`, or `-i never -c never` as before.
- **Breaking:** The command shown after `$` has quotes where they are needed, so you can copy it: `$ git commit -m 'two words'`.
- `--dry-run` can also stand before or right after `meta`, as in `gitter --dry-run meta sync`. Before, that was an error.
- The help of a command shows only the options that make a difference to it, and is easier to understand.
- `--dry-run` says how many projects the command would run in.
- **Breaking:** Lines about projects no longer end in spaces, and neither do ages such as `2 h`. This only matters if a script relies on them.

### Fixed

- If `gitter meta add --clone` refuses to download a project because the location is unsafe, it no longer adds that project to the list anyway.
- On Mac and Linux, `gitter` no longer crashes when you send its results to a program that stops reading early, such as `gitter list | head`.
- `gitter meta status` now says when a project has no commits yet. Before, it said "detached", as if you had left your branch.
- Results and error messages that you save to a file no longer contain color codes, and neither does the text of `gitter help` topics. Errors on the screen keep their color when you send the results elsewhere.
- Columns line up when names contain accents or wide characters, such as `Zoë` or `日本`.
- The output of a command that doesn't end its last line no longer runs into the next project.
- Names, dates and commit messages can be read on a light background. Before, they were white.
- `gitter meta sync --filter` downloads only the projects that match the filter. Before, it downloaded all of them. `gitter meta` and `gitter meta list` follow the filter too.
- You can leave out the space after a short option, as in `gitter -d1 pull`. Before, `gitter` passed `-d1` on to Git, which failed.
- Sizes are rounded, for example to `6.7M`. Before, `gitter` could show `6.71484375M`.
- A bare project no longer shows a language. Before, `gitter` took the language of the projects next to it.
- If the value of an option is also the name of a command, as in `gitter -C script list`, the error message now tells you to write `--pwd=script`. Before, it only said that the value was missing, or complained about something else.
- `gitter help completions` shows a line for Elvish that works. The one before failed with an error.
- The units of ages line up: the `mi` of `8 mi` starts below the `h` of `30 h`.

## [0.3.4] - 2026-12-27

### New

- Try a command safely first: `--dry-run` shows what would happen without doing it.
- More ways to pick projects: by changes you haven't sent or received yet, work you set aside, unfinished operations, web address, or author.
- You can search for text that contains spaces by putting it in quotes.
- `gitter list --json` and `gitter meta status --json` give results that other programs can read.

### Changed

- **Breaking:** If a command fails in any project, `gitter` now reports failure as a whole and lists what went wrong at the end. It still tries every project.
- **Breaking:** If `gitter` doesn't understand your filter, it stops. Before, it ignored the filter and ran in every project.
- **Breaking:** With `gitter exec`, every option after the program's name goes to that program, not to `gitter`.
- **Breaking:** In PowerShell, a command whose path has a placeholder in it must be written like this: `& "./{_name_}/run.sh"`.
- Projects that use some of Git's newer storage formats now show up. They were skipped before.

### Fixed

- Placeholders (such as `{_name_}`, which stands for the project's name) work properly inside quotes and in more complex scripts.
- Some PowerShell scripts did nothing, without any warning. They now run.
- Several cases where `gitter` crashed now work or give a clear message.
- The help for filters lists the right time units.

### Safety

- Text from a project, such as a commit message, can no longer be run as a command by accident in shell commands and scripts.
- A project list from someone else can no longer make `gitter` put files outside your work folder or in other unsafe places.

## [0.3.3] - 2026-12-03

### New

- `--cwd` does the same as `--pwd`, and `gitter completions` the same as `gitter completion`.
- You can choose which project list to use right after `gitter meta`, with `--file`.
- Instructions for installing with mise.

### Changed

- `gitter meta save` is now called `dump`, and `restore` is now called `sync`. The old names still work.
- Finding and filtering projects is faster.

### Fixed

- Text with spaces in a command is no longer split up by mistake.
- If a program isn't installed, you get a clear message instead of a crash.

## [0.3.2] - 2026-10-07

### Fixed

- The downloaded program can be run straight away. Before, you first had to mark it as a program yourself.

## [0.3.1] - 2026-10-05

### New

- Show more about each project: whether it is ahead of or behind the online copy, whether something is unfinished, the last commit message, your Git name and email, and how many tags, remotes, worktrees and stashes it has.
- A full [usage guide](docs/README.md).

### Changed

- Much less waiting: `gitter` only looks up the details it needs.
- The main programming language is no longer shown by default, because it was slow to work out. You can still ask for it with `{_language_}`.

### Fixed

- Projects with missing author details no longer cause a crash.

## [0.3.0] - 2026-10-03

### New

- `gitter meta` can create an empty list, remove projects from it, and check your projects against it.
- It can also download a project as you add it, download several at once, update an existing list, and use a list file of your choice.

### Changed

- **Breaking:** `gitter meta` is written differently: for example `gitter meta add <URL>` instead of `gitter meta --add --url <URL>`. `gitter meta --info` is now `gitter meta list`.
- **Breaking:** Some other commands are simpler to type: `gitter completion zsh`, `gitter help filters` and `gitter script ./task.sh --shell zsh`.
- **Breaking:** In `gitter meta add`, `-N` now means name and `-n` means dry run.
- Common options can go before or after the command.
- Project lists from older versions still work.

## [0.2.5] - 2026-09-15

### New

- When you download your projects again, `--no-checkout` leaves each one on its default branch.

### Changed

- Updated the building blocks that `gitter` is made with.

## [0.2.4] - 2026-07-02

### New

- `{_time:rc_}` shows the age of the last commit in more detail, such as years, months and days together.

### Changed

- **Breaking:** When you filter by age, minutes are now `mi` and months are `mo`. Weeks no longer work, so use days instead.

### Fixed

- Projects come in the same order whichever way you run a Git command.

## [0.2.3] - 2026-07-01

### New

- `{_nesting_}` shows how many folders deep a project is.

### Changed

- **Breaking:** In `gitter meta`, `-n` now means name and `-N` means dry run.
- Projects closer to your current folder are listed first.
- Ages are shorter: `2h` instead of `2 hours ago`.

### Fixed

- `gitter` recognises which shell (command-line program) you use.

## [0.2.2] - 2026-06-24

### Changed

- **Breaking:** Some commands are written with dashes: for example `gitter completion --zsh` and `gitter meta --save`.
- **Breaking:** Options must come after the command, such as `gitter list --max-depth 3`.
- **Breaking:** Results are lined up in columns by default. Use `--align never` to turn that off.
- **Breaking:** The short names `c` and `comp` (for `completion`) and `m` (for `meta`) are gone.
- Typing just `gitter` shows the help.

## [0.2.1] - 2026-06-23

### New

- `gitter meta` keeps a list of your projects in a file, so you can download them all again, for example on a new computer.
- Show the web address of each project's online copy.
- Hide the line about each project with `--show-info never`.
- Use placeholders inside script files with `--placeholder`.

### Changed

- **Breaking:** `gitter script` needs `--path` to know which script to run.
- Error messages are kept apart from normal results, so they don't get mixed up when you save the results.

### Removed

- **Breaking:** The `{_contrib:…_}` placeholders for contributor details, because they were slow.

### Fixed

- Filtering by the age of the last commit works correctly.

## [0.2.0] - 2026-06-18

### New

- Choose the order of the projects with `--sort`, and turn it around with `--reverse`.
- Show each project's size and main programming language, and filter by language.

### Changed

- **Breaking:** `--status-template`, which sets what is shown for each project, is now `--info-template`. Its short form is `-t` instead of `-s`.
- The program is a smaller download.

## [0.1.3] - 2026-06-18

### New

- `gitter` works with "bare" projects, which hold only the history and no working files, as on a server.

### Changed

- **Breaking:** The placeholders for a commit's ID are now `{_hash:f_}` and `{_hash:8_}`, instead of `{_commit:f_}` and `{_commit:8_}`.

## [0.1.2] - 2026-06-16

### New

- See and filter the projects that have unsaved work, meaning changes you haven't committed yet.
- Show who contributed to a project.
- Hide the command being run with `--show-command never`, or its results with `--quiet`.

### Changed

- **Breaking:** `--template` is now `--status-template`. Its short form is `-s` instead of `-T`.
- **Breaking:** The placeholder for the date of the last commit is now `{_time:a_}` instead of `{_time:d_}`.

## [0.1.1] - 2026-06-16

### New

- When you combine filters, you can write "and" as `&&` or `&`, and "or" as `||` or `|`.
- Instructions for installing with Cargo and Homebrew.

## [0.1.0] - 2026-06-15

The first version. It can:

- find all the Git projects in a folder and list them;
- run a Git command, a program or a script in every one of them;
- fill in details such as the project's name in your commands, using placeholders;
- pick projects by folder, name, branch or how recently they changed;
- skip the projects you name in a `.gitterignore` file;
- complete commands for you when you press Tab, and explain itself with built-in help.

[Unreleased]: https://github.com/eendroroy/gitter-rs/compare/0.8.0...development
[0.8.0]: https://github.com/eendroroy/gitter-rs/compare/0.7.0...0.8.0
[0.7.0]: https://github.com/eendroroy/gitter-rs/compare/0.6.1...0.7.0
[0.6.1]: https://github.com/eendroroy/gitter-rs/compare/0.6.0...0.6.1
[0.6.0]: https://github.com/eendroroy/gitter-rs/compare/0.5.0...0.6.0
[0.5.0]: https://github.com/eendroroy/gitter-rs/compare/0.4.0...0.5.0
[0.4.0]: https://github.com/eendroroy/gitter-rs/compare/0.3.4...0.4.0
[0.3.4]: https://github.com/eendroroy/gitter-rs/compare/0.3.3...0.3.4
[0.3.3]: https://github.com/eendroroy/gitter-rs/compare/0.3.2...0.3.3
[0.3.2]: https://github.com/eendroroy/gitter-rs/compare/0.3.1...0.3.2
[0.3.1]: https://github.com/eendroroy/gitter-rs/compare/0.3.0...0.3.1
[0.3.0]: https://github.com/eendroroy/gitter-rs/compare/0.2.5...0.3.0
[0.2.5]: https://github.com/eendroroy/gitter-rs/compare/0.2.4...0.2.5
[0.2.4]: https://github.com/eendroroy/gitter-rs/compare/0.2.3...0.2.4
[0.2.3]: https://github.com/eendroroy/gitter-rs/compare/0.2.2...0.2.3
[0.2.2]: https://github.com/eendroroy/gitter-rs/compare/0.2.1...0.2.2
[0.2.1]: https://github.com/eendroroy/gitter-rs/compare/0.2.0...0.2.1
[0.2.0]: https://github.com/eendroroy/gitter-rs/compare/0.1.3...0.2.0
[0.1.3]: https://github.com/eendroroy/gitter-rs/compare/0.1.2...0.1.3
[0.1.2]: https://github.com/eendroroy/gitter-rs/compare/0.1.1...0.1.2
[0.1.1]: https://github.com/eendroroy/gitter-rs/compare/0.1.0...0.1.1
[0.1.0]: https://github.com/eendroroy/gitter-rs/tree/0.1.0
