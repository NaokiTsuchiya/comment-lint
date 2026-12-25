# `explain` describes the rules

```console
$ comment-lint explain
block-comment     Block comments (/* */) are not allowed.
docblock          Docblocks may hold allowed tags only, not descriptions.
file-header       A comment at the top of a file, detached from code, is not allowed.
max-lines         Consecutive line comments are limited to a number of lines.
required-pattern  A standalone comment must match a pattern.
forbidden-pattern A comment must not match any of the patterns.
trailing-note     A trailing comment must be a short note right after a literal value.
$ comment-lint explain max-lines
max-lines

Consecutive line comments are limited to a number of lines.

Reports a run of standalone line comments longer than max. The comment lines right above a tool directive are counted the same way.

Options: enabled, message, max (default 2).
$ comment-lint explain nope
[stderr] comment-lint: unknown rule: nope
[exit 2]
```
