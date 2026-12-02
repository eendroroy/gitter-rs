# Benchmarks

This directory contains micro-benchmarks for common repository workflows.

## Included benchmark target

- `repository_commands`: measures end-to-end command latency for
  - `gitter list`
  - `gitter git rev-parse --short HEAD`
  - `gitter exec echo ok`

The benchmark fixture setup uses `scripts/create_test_repos.sh` and writes repositories under `.local`.

## Run

```bash
cargo bench --bench repository_commands
```

## Faster local iteration

```bash
cargo bench --bench repository_commands -- --sample-size 10 --warm-up-time 0.2 --measurement-time 0.5
```

