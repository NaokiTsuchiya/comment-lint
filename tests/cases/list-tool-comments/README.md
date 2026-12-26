# `list` leaves out tool directives and allowed notes

```console
$ comment-lint list
a.yml:5: build
a.yml:6: keep this
b.php:2: @return int @throws E when closed
two-in-braces.tsx:3: one
$ comment-lint list --all a.yml
a.yml:2: checkout
a.yml:4: renovate: datasource=npm
a.yml:5: build
a.yml:6: keep this
$ comment-lint list --all two-in-braces.tsx
two-in-braces.tsx:3: one
two-in-braces.tsx:4: eslint-disable no-console
$ comment-lint list --format json b.php
{
  "comments": [
    {
      "path": "b.php",
      "line": 2,
      "end_line": 5,
      "column": 1,
      "kind": "doc",
      "trailing": false,
      "code": "",
      "text": "@return int\n@throws E when closed"
    }
  ],
  "errors": []
}
```
