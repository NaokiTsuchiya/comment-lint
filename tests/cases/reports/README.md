# Output formats

Violations in the order of the paths, and exit code 1.

```console
$ comment-lint check
a,b.toml:1:9: a trailing comment is allowed only right after a string, number or date literal [trailing-note]
a.toml:1:1: a comment at the top of a file, detached from code, is not allowed [file-header]
sub/b.ts:1:6: block comments are not allowed [block-comment]
[stderr] comment-lint: 3 violation(s)
[exit 1]
$ comment-lint check --format json a,b.toml
{
  "violations": [
    {
      "path": "a,b.toml",
      "line": 1,
      "end_line": 1,
      "column": 9,
      "rule": "trailing-note",
      "message": "a trailing comment is allowed only right after a string, number or date literal"
    }
  ],
  "errors": []
}
[stderr] comment-lint: 1 violation(s)
[exit 1]
```

GitHub annotations escape `,` in a path, and `%` and line breaks in a message.

```console
$ comment-lint check --format github a,b.toml
::error file=a%2Cb.toml,line=1,col=9,title=comment-lint/trailing-note::a trailing comment is allowed only right after a string, number or date literal
[stderr] comment-lint: 1 violation(s)
[exit 1]
$ comment-lint check --format github --config annotations.toml sub
::error file=sub/b.ts,line=1,col=6,title=comment-lint/block-comment::100%25 no%0D%0Ablocks
[stderr] comment-lint: 1 violation(s)
[exit 1]
```
