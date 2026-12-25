# `list` keeps a note that the config does not allow

Only the text `one` is allowed:

```console
other-text$ comment-lint list
a.yml:2: two
```

With the rule off, no note is an allowed one:

```console
rule-off$ comment-lint list
a.yml:1: one
a.yml:2: two
```

The same with the rule off in `gen` only:

```console
override$ comment-lint list
gen/a.yml:1: one
```
