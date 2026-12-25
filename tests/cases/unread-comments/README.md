# Syntax errors that hide comments

The exit code is 2 when lines that look like comments were not read. A syntax error without such lines, as in `a.toml`, is a warning.

```console
$ comment-lint check
[stderr] comment-lint: a.toml: syntax error, comments may be incomplete
[stderr] comment-lint: few.sh: syntax error, lines that look like comments were not read: 4, 6
[stderr] comment-lint: five.sh: syntax error, lines that look like comments were not read: 4, 5, 6, 7, 8
[stderr] comment-lint: many.sh: syntax error, lines that look like comments were not read: 2, 3, 4, 5, 6 and 2 more
[exit 2]
$ comment-lint check a.toml
[stderr] comment-lint: a.toml: syntax error, comments may be incomplete
$ comment-lint check few.sh --format github
::error file=few.sh,line=4,title=comment-lint::syntax error, lines that look like comments were not read: 4, 6
[stderr] comment-lint: few.sh: syntax error, lines that look like comments were not read: 4, 6
[exit 2]
$ comment-lint check few.sh --format json
{
  "violations": [],
  "errors": [
    {
      "path": "few.sh",
      "kind": "unread",
      "message": "syntax error, lines that look like comments were not read: 4, 6",
      "lines": [
        4,
        6
      ]
    }
  ]
}
[stderr] comment-lint: few.sh: syntax error, lines that look like comments were not read: 4, 6
[exit 2]
$ comment-lint list few.sh
few.sh:2: read
[stderr] comment-lint: few.sh: syntax error, lines that look like comments were not read: 4, 6
[exit 2]
```
