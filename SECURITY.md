# Security policy

## Supported versions

Security fixes go into the [latest release](https://github.com/eendroroy/gitter-rs/releases/latest) only. Please check that the problem still exists there.

## Reporting a vulnerability

Do not open a public issue. Report it in private, in one of these ways:

- [Report a vulnerability](https://github.com/eendroroy/gitter-rs/security/advisories/new) on GitHub
- Write to the maintainer, at the email address on [their GitHub profile](https://github.com/eendroroy)

Please include:

- the output of `gitter --version`, and your operating system
- the steps to reproduce the problem
- what an attacker could do with it

The maintainer will look into it, tell you what they find, and credit you in the release notes if you like. Please keep the problem private until a fix is released.

## What counts

`gitter` runs the commands that you give it, so a harmful command that you wrote yourself is not a vulnerability. These are:

- A repository can make `gitter` run something that you did not ask for, for example through the name of a branch, folder or author that a placeholder puts into a command.
- A metafile makes `gitter meta` write outside the workspace, or run something.
- `gitter` shows or stores a secret, such as a password in a remote URL, where you would not expect it.
