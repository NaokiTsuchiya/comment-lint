# Where the config is searched

The config is the nearest one from the current directory up to the root of the repository. Its patterns are relative to its own directory, not to the current one.

The config at the root excludes everything but `gen`:

```console
$ comment-lint check
gen/a.ts:2:1: comments are limited to 2 lines [max-lines]
[stderr] comment-lint: 1 violation(s)
[exit 1]
lib/pkg$ comment-lint check
[stderr] comment-lint: nothing was read: no file to read in the current directory
lib/pkg$ comment-lint check ../..
../../gen/a.ts:2:1: comments are limited to 2 lines [max-lines]
[stderr] comment-lint: 1 violation(s)
[exit 1]
```

The one in `app` excludes `app/gen` only:

```console
app$ comment-lint check
pkg/a.ts:2:1: comments are limited to 2 lines [max-lines]
[stderr] comment-lint: 1 violation(s)
[exit 1]
app/pkg$ comment-lint check ../..
../../gen/a.ts:2:1: comments are limited to 2 lines [max-lines]
../../lib/pkg/a.ts:2:1: comments are limited to 2 lines [max-lines]
a.ts:2:1: comments are limited to 2 lines [max-lines]
[stderr] comment-lint: 3 violation(s)
[exit 1]
```

The patterns of a config that `--config` names are relative to the root of the repository, so the one in `app` now excludes `gen`:

```console
app/pkg$ comment-lint check --config ../.comment-lint.toml ../..
../../lib/pkg/a.ts:2:1: comments are limited to 2 lines [max-lines]
../gen/a.ts:2:1: comments are limited to 2 lines [max-lines]
a.ts:2:1: comments are limited to 2 lines [max-lines]
[stderr] comment-lint: 3 violation(s)
[exit 1]
```
