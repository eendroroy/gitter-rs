[Usage guide](../USAGE.md)

# Ignore repositories

Place a `.gitterignore` file in a workspace directory to exclude matching repositories during discovery. Patterns are relative to the directory containing that file, and match the path from there, not just the name: `legacy` does not ignore `services/legacy`. You can also start with `./`, as in the output: `./services/legacy`.

```text
# Ignore one repository path
services/legacy

# Ignore paths beginning with this text
experimental*

# Ignore repositories below a direct child directory
generated/*

# Ignore repositories below child directories with this prefix
vendor-*/*
```

See `gitter help gitterignore` for the supported pattern forms.
