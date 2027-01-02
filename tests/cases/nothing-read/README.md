# A warning when nothing was read

A path that exists but has no file to read does not change the exit code. Without a word, it would look like a clean check.

```console
$ comment-lint check main.go
[stderr] comment-lint: main.go: not read: its name is not one of a supported language
$ comment-lint check --format json generated/a.ts
{
  "violations": [],
  "errors": []
}
[stderr] comment-lint: generated/a.ts: not read: `exclude` in the config leaves it out
$ comment-lint list docs main.go
[stderr] comment-lint: docs: not read: no file to read in this directory
[stderr] comment-lint: main.go: not read: its name is not one of a supported language
docs$ comment-lint check
[stderr] comment-lint: nothing was read: no file to read in the current directory
```

Files that are left out next to one that is read are not named, so a hook can pass every changed file.

```console
$ comment-lint check main.go generated/a.ts a.toml
```

At most five paths are named.

```console
$ comment-lint check docs/a.md docs/b.md docs/c.md docs/d.md docs/e.md
[stderr] comment-lint: docs/a.md: not read: its name is not one of a supported language
[stderr] comment-lint: docs/b.md: not read: its name is not one of a supported language
[stderr] comment-lint: docs/c.md: not read: its name is not one of a supported language
[stderr] comment-lint: docs/d.md: not read: its name is not one of a supported language
[stderr] comment-lint: docs/e.md: not read: its name is not one of a supported language
$ comment-lint check docs/a.md docs/b.md docs/c.md docs/d.md docs/e.md main.go generated
[stderr] comment-lint: docs/a.md: not read: its name is not one of a supported language
[stderr] comment-lint: docs/b.md: not read: its name is not one of a supported language
[stderr] comment-lint: docs/c.md: not read: its name is not one of a supported language
[stderr] comment-lint: docs/d.md: not read: its name is not one of a supported language
[stderr] comment-lint: docs/e.md: not read: its name is not one of a supported language
[stderr] comment-lint: 2 more not read
```
