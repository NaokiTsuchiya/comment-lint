# Paths limit the files that are read

```console
$ comment-lint check
a.toml:1:1: a comment at the top of a file, detached from code, is not allowed [file-header]
app/[id]/a.toml:1:1: a comment at the top of a file, detached from code, is not allowed [file-header]
app/i/a.toml:1:1: a comment at the top of a file, detached from code, is not allowed [file-header]
sub/b.toml:1:1: a comment at the top of a file, detached from code, is not allowed [file-header]
sub/deep/c.yml:1:1: a comment at the top of a file, detached from code, is not allowed [file-header]
[stderr] comment-lint: 5 violation(s)
[exit 1]
$ comment-lint check sub
sub/b.toml:1:1: a comment at the top of a file, detached from code, is not allowed [file-header]
sub/deep/c.yml:1:1: a comment at the top of a file, detached from code, is not allowed [file-header]
[stderr] comment-lint: 2 violation(s)
[exit 1]
$ comment-lint check a.toml ./sub/deep/c.yml a.toml
a.toml:1:1: a comment at the top of a file, detached from code, is not allowed [file-header]
sub/deep/c.yml:1:1: a comment at the top of a file, detached from code, is not allowed [file-header]
[stderr] comment-lint: 2 violation(s)
[exit 1]
```

A path is a name, not a pattern: `[id]` does not match `i`.

```console
$ comment-lint check app/[id]/a.toml
app/[id]/a.toml:1:1: a comment at the top of a file, detached from code, is not allowed [file-header]
[stderr] comment-lint: 1 violation(s)
[exit 1]
```
