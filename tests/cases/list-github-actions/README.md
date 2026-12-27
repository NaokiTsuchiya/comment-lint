# `list` leaves out the version of a pinned action

The reason for a permission is prose, so it is listed:

```console
default$ comment-lint list
a.yml:2: checkout
a.yml:5: latest
```

The version is listed when `check` reports it:

```console
stricter$ comment-lint check
a.yml:4:69: the comment on this line does not match the allowed form [trailing-note]
a.yml:5:66: the comment on this line does not match the allowed form [trailing-note]
[stderr] comment-lint: 2 violation(s)
[exit 1]
stricter$ comment-lint list
a.yml:2: checkout
a.yml:4: v7.0.1
a.yml:5: latest
```

With the rule off, `check` does not report it:

```console
rule-off$ comment-lint list
a.yml:2: checkout
a.yml:5: latest
```
