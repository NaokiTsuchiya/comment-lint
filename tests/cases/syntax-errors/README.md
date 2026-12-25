# Files with syntax errors

A syntax error is a warning. It does not change the exit code.

```console
$ comment-lint check
[stderr] comment-lint: a,b.toml: syntax error, comments may be incomplete
$ comment-lint check --format github
::warning file=a%2Cb.toml,title=comment-lint::syntax error, comments may be incomplete
[stderr] comment-lint: a,b.toml: syntax error, comments may be incomplete
$ comment-lint check --format json
{
  "violations": [],
  "errors": [
    {
      "path": "a,b.toml",
      "kind": "syntax",
      "message": "syntax error, comments may be incomplete"
    }
  ]
}
[stderr] comment-lint: a,b.toml: syntax error, comments may be incomplete
$ comment-lint list --format json
{
  "comments": [
    {
      "path": "a,b.toml",
      "line": 1,
      "end_line": 1,
      "column": 9,
      "kind": "line",
      "trailing": true,
      "code": "x = = 1 ",
      "text": "note"
    }
  ],
  "errors": [
    {
      "path": "a,b.toml",
      "kind": "syntax",
      "message": "syntax error, comments may be incomplete"
    }
  ]
}
[stderr] comment-lint: a,b.toml: syntax error, comments may be incomplete
```
