[Usage guide](README.md)

# Ignore repositories

`gitter` leaves out the repositories that a `.gitterignore` file names. Put it in the workspace, or in any directory below it. It has the format of [`.gitignore`](https://git-scm.com/docs/gitignore):

```text
# Every directory called legacy, at any depth
legacy

# Only the one next to this file
/scratch

# Everything in archive
archive/

# Everything in vendor, except vendor/ours
vendor/*
!vendor/ours
```

| Pattern | What it ignores |
| --- | --- |
| `name` | Directories with this name, at any depth |
| `/name` or `./name` | Only the one next to the file. `./` is how `gitter` shows paths |
| `path/to/repo` | This path. A pattern with a `/` at the start or in the middle starts at the directory of the file |
| `*`, `?`, `[a-z]` | Any text, one character, or one of these characters, but never a `/` |
| `**` | Any number of directories: `libs/**/old`, `**/old`, `libs/**` |
| `!pattern` | Nothing: it brings back what a line above has ignored |
| `# text` | Nothing: it is a comment. For a name that starts with `#` or `!`, write `\#` or `\!` |

If a directory is ignored, so is everything in it. The last pattern that matches counts, and a file further down comes before those above it.

`gitter` does not look into ignored directories. That makes it faster in large ones, and there is no warning if one cannot be opened, but a repository in them cannot be brought back with `!`. Ignore the contents instead, as with `vendor/*` above. To allow only some directories:

```text
/*
!/apps
!/libs
```

## What is different from Git

- The patterns are only compared with directories, so `name` and `name/` are the same.
- `gitter` does not read `.gitignore`, your global ignore file, or a `.gitterignore` above the workspace.
- The file cannot ignore the directory it is in. If the workspace is a repository itself, leave it out with [`--filter`](filters.md).
- A pattern that is not valid is an error, so that no command runs where it should not.

`gitter help gitterignore` shows a summary.
