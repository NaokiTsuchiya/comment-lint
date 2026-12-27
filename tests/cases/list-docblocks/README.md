# `list` leaves out docblocks that hold only types

```console
$ comment-lint list
a.php:8: @param int $cents never negative
a.php:13: @param int $cents @author Someone
$ comment-lint list --all
a.php:2: @param array<string, int> $rates @return list<string>
a.php:8: @param int $cents never negative
a.php:13: @param int $cents @author Someone
$ comment-lint check
a.php:13:1: docblock tag @author is not in the allowed tags [docblock]
[stderr] comment-lint: 1 violation(s)
[exit 1]
```
