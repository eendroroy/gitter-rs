[Usage guide](../USAGE.md)

# Getting started

[Install `gitter`](../README.md#installation), then go to a directory with repositories in it. There is nothing to set up.

```sh
cd ~/work                       # a directory with repositories in it
gitter ls                       # which repositories are there?
gitter ls -f 'dirty: || unpushed:' # which have uncommitted or unpushed work?
gitter --dry-run pull           # what would run?
gitter pull                     # run `git pull` in each of them
```

`gitter ls` prints a line for each repository, with its path, `dirty` if there are uncommitted changes or new files, its branch, latest commit, the age of that commit and its author:

```text
./scratch          main  8c5c2e75  2 h  Ada Lovelace
./apps/web  dirty  main  1d86c6ac  3 d  Ada Lovelace
./libs/api         dev   f2e91f8e  4 d  Ada Lovelace
```

A path that starts with `./` is below the directory you are in. If that directory is a repository itself, it is listed first, by its name alone.

Commands print that line, the command, and then what the command prints:

```text
./apps/web  dirty  main  1d86c6ac  3 d  Ada Lovelace
$ git status -s
?? notes.txt
```

Try a command that changes something with `--dry-run` first, as above.

## Your own defaults

If you always want another order, depth or line, you do not have to type the options each time:

```sh
gitter run --init   # create a configuration file, with all defaults
```

Change the values in it, or save commands there. A single command can also have [its own defaults](configuration.md#defaults-for-one-command): with `tree = true` below `[defaults.list]`, `gitter ls` always shows a tree. See [configuration file](configuration.md).

## Next steps

- [Common options](options.md): choose the directory, the order, and how many repositories to run in at once.
- [Commands](commands.md): run other programs and scripts, not only Git.
- [Filter expressions](filters.md): choose the repositories.
- [Recipes](recipes.md): commands for common tasks.
