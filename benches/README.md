# Benchmarks

This directory contains micro-benchmarks for common repository workflows.

## Included benchmark target

- `repository_commands`: measures end-to-end command latency for
  - `gitter list`
  - `gitter git rev-parse --git-dir`
  - `gitter exec echo ok`

Each run creates the same 50 small repositories in a new temporary directory, and deletes them at the end. One is bare, and one has no commits. Your own settings of Git and `gitter` do not count. If a command fails, the benchmark stops with its error.

The numbers depend on the computer, so compare only those from the same one, with nothing else running.

## Run

```bash
cargo bench --bench repository_commands
```

## Faster local iteration

```bash
cargo bench --bench repository_commands -- --sample-size 10 --warm-up-time 0.2 --measurement-time 0.5
```

