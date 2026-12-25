# Overrides switch rules off by path

The config at the root switches `block-comment` off in `app/gen`:

```console
$ comment-lint check
a.ts:1:6: block comments are not allowed [block-comment]
app/a.ts:1:6: block comments are not allowed [block-comment]
gen/a.ts:1:6: block comments are not allowed [block-comment]
lib/a.ts:1:6: block comments are not allowed [block-comment]
lib/gen/a.ts:1:6: block comments are not allowed [block-comment]
[stderr] comment-lint: 5 violation(s)
[exit 1]
app$ comment-lint check
a.ts:1:6: block comments are not allowed [block-comment]
[stderr] comment-lint: 1 violation(s)
[exit 1]
app$ comment-lint check gen/a.ts
```

The one in `lib` does so in `lib/gen`. Its patterns are relative to `lib`:

```console
lib$ comment-lint check
a.ts:1:6: block comments are not allowed [block-comment]
[stderr] comment-lint: 1 violation(s)
[exit 1]
$ comment-lint check lib/gen
lib/gen/a.ts:1:6: block comments are not allowed [block-comment]
[stderr] comment-lint: 1 violation(s)
[exit 1]
```

With `--config`, they are relative to the root of the repository, so `lib/gen` is not switched off:

```console
lib$ comment-lint check --config .comment-lint.toml ..
../a.ts:1:6: block comments are not allowed [block-comment]
../app/a.ts:1:6: block comments are not allowed [block-comment]
../app/gen/a.ts:1:6: block comments are not allowed [block-comment]
a.ts:1:6: block comments are not allowed [block-comment]
gen/a.ts:1:6: block comments are not allowed [block-comment]
[stderr] comment-lint: 5 violation(s)
[exit 1]
```
