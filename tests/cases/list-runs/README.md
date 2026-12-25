# `list` joins a run of line comments

```console
$ comment-lint list
a.ts:2: one, two.
a.ts:4: note
a.ts:5: reason
a.ts:8: block
a.ts:9: three
b.tsx:3: one two
$ comment-lint list --all a.ts
a.ts:2: one, two.
a.ts:4: note
a.ts:5: reason
a.ts:6: @ts-expect-error
a.ts:8: block
a.ts:9: three
$ comment-lint list --format json a.ts
{
  "comments": [
    {
      "path": "a.ts",
      "line": 2,
      "end_line": 3,
      "column": 3,
      "kind": "line",
      "trailing": false,
      "code": "  ",
      "text": "one,\ntwo."
    },
    {
      "path": "a.ts",
      "line": 4,
      "end_line": 4,
      "column": 6,
      "kind": "line",
      "trailing": true,
      "code": "b(); ",
      "text": "note"
    },
    {
      "path": "a.ts",
      "line": 5,
      "end_line": 5,
      "column": 1,
      "kind": "line",
      "trailing": false,
      "code": "",
      "text": "reason"
    },
    {
      "path": "a.ts",
      "line": 8,
      "end_line": 8,
      "column": 1,
      "kind": "block",
      "trailing": false,
      "code": "",
      "text": "block"
    },
    {
      "path": "a.ts",
      "line": 9,
      "end_line": 9,
      "column": 1,
      "kind": "line",
      "trailing": false,
      "code": "",
      "text": "three"
    }
  ],
  "errors": []
}
```
