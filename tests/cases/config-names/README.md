# Names of the config file

The defaults apply without a config.

```console
$ comment-lint check a.ts
a.ts:2:1: block comments are not allowed [block-comment]
a.ts:3:1: comments are limited to 2 lines [max-lines]
[stderr] comment-lint: 2 violation(s)
[exit 1]
```

`.comment-lint.toml` switches `block-comment` off.

```console
dotted$ comment-lint check
a.ts:3:1: comments are limited to 2 lines [max-lines]
[stderr] comment-lint: 1 violation(s)
[exit 1]
```

`comment-lint.toml` wins over `.comment-lint.toml`. It switches `max-lines` off.

```console
both$ comment-lint check
a.ts:2:1: block comments are not allowed [block-comment]
[stderr] comment-lint: 1 violation(s)
[exit 1]
```

`--config` names any other file, before or after the command.

```console
$ comment-lint check --config other/config.toml a.ts
$ comment-lint --config other/config.toml check a.ts
```
