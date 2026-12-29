[Usage guide](README.md)

# Filter expressions

Use `-f`/`--filter` with one or more clauses. Combine clauses with `&&` (AND), `||` (OR), `!` (NOT), and parentheses. A single `&` or `|` works too.

```sh
gitter list -f 'name:api'
gitter list -f 'path:services+ && (branch:main || branch:release+)'
gitter list -f '!(name:test+ || name:temp+)'
```

An empty filter is an error, so that a variable without a value, as in `-f "$FILTER"`, does not select every repository.

Supported clause prefixes are `path`, `name`, `branch`, `language`, `dirty`, `bare`, `active`, `ahead`, `behind`, `unpushed`, `upstream`, `label`, `worktree`, `stash`, `state`, `remote`, and `author`. For text values:

| Pattern | Match |
| --- | --- |
| `value` | Exact match |
| `value+` | Starts with `value` |
| `+value` | Ends with `value` |
| `+value+` | Contains `value` |

`path:` compares the directory that contains the repository, relative to the workspace and ending in `/`. A repository `services/api` matches `path:services/` or `path:services+`, and one at the top of the workspace has an empty path. You can also start with `./`, as in the output: `path:./services/`.

Quote a value that contains spaces or any of `( ) & | !`, and keep `+` wildcards outside the quotes:

```sh
gitter list -f 'author:"Ada Lovelace"'
gitter list -f 'author:+"van R"+'
```

`dirty:` and `bare:` test whether a repository has uncommitted changes or is bare; the text after the colon is ignored. `active:` compares the age of the last commit. Valid duration units are `y` (years), `mo` (months), `d` (days), `h` (hours), `mi` (minutes), and `s` (seconds); multiple units can be combined:

```sh
gitter list -f 'active:<7d'
gitter list -f 'active:>1y3mo'
gitter list -f 'active:2d'
```

`<duration` means newer than the duration; `>duration` means older. An unprefixed duration matches commits approximately that age (within one minute).

`ahead:`, `behind:`, `unpushed:` and `stash:` take `N`, `>N`, `<N`, or nothing (more than zero); repositories without an upstream never match `ahead` or `behind`. `state:` matches any in-progress operation, `state:rebase` a specific one. `remote:` matches the fetch URL of any remote and `author:` the latest commit author's name or email, using the text patterns above. If an address has a [password](metafile.md#passwords), output leaves it out, but `remote:` compares with the whole address. So start with a `+`: `remote:+example.com/team/api.git`.

`label:` matches repositories by their [labels](metafile.md#labels) in the metafile, such as `label:backend`. `label:` alone matches those with any label. Without a metafile, it is an error.

`worktree:` matches linked worktrees, and `worktree:api` those of the repository `api`. They are only found with [`--worktrees`](options.md#linked-worktrees).

`unpushed:` counts the commits of all local branches, and of a detached `HEAD`, that are on no remote. Unlike `ahead:`, it also finds a branch that was never pushed. In a repository without a remote, that is every commit; a mirror has no count and never matches.

`upstream:` matches if the current branch has an upstream, `upstream:gone` if it had one that was deleted, which often means that the branch was merged, and `upstream:origin/main` that one. All of these know only what was fetched last, so run `gitter fetch --prune` first.

```sh
gitter list -f 'unpushed: || stash:'
gitter list -f 'upstream:gone'
gitter list -f 'behind:>5 && !state:'
gitter list -f 'remote:+github.com+'
```
