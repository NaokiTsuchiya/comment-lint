# Invariants

What must stay true in comment-lint whatever the input is, and what breaks when it does not.

An invariant is either **proved** or **tested**. A proof covers every possible value within the limits written next to it. A test tries random inputs: at least 200 per invariant on a pull request, and 10,000 with a new seed every day.

## Proved: which lines `--changed-since` looks at

The diff is reduced to ranges of added lines. Adding lines 3, 4 and 12 gives `3-4` and `12-12`. A mistake here hides a violation without any message.

| Invariant | Example | If it breaks |
| --- | --- | --- |
| **An added line is recorded, and no other line is.** The ranges stay in order and never overlap. | After `3-4`, adding 5 gives `3-5`. Adding 12 gives `3-4` and `12-12`. | A new comment is skipped, or an old one is reported. |
| **A comment is checked exactly when one of its lines was added.** | With `3-5` recorded, a comment on lines 5 to 8 is checked. One on lines 6 to 8 is not. | The same. |
| **An octal escape is read back as the byte git wrote.** Anything that is not such an escape is refused. | `\177` is the byte 127. `\399` is refused. | A file with a control character in its name is skipped. |

Limits:

- The first two are proved for every line number, starting from at most two recorded ranges. The code only looks at the last range when it adds a line, so more ranges should make no difference, but that is reasoning and not part of the proof.
- The first one relies on git listing the added lines from top to bottom.
- Reading the diff itself is tested, not proved.

The proofs are in [`src/git/proofs.rs`](../src/git/proofs.rs), in the order of the table. [Kani](https://model-checking.github.io/kani/) checks them on every pull request.

## Tested: everything around it

| Invariant | If it breaks |
| --- | --- |
| The ranges read from a diff are the lines that were added, also when a line looks like a diff header or a file name needs quotes. | `--changed-since` checks the wrong lines. |
| Comments come in the order of the file, and each position lies inside the file. | A report points at the wrong place. |
| Text in a string is never a comment. | `"# not a comment"` is reported. |
| A violation starts where a comment starts, and violations are in the order of the file. | A report points at code. |
| A line comment on a line of its own belongs to exactly one run of comments, unless it is a tool directive. A run has no gaps. | `max-lines` counts wrong, or a comment is reported twice. |
| A rule that is switched off reports nothing. | The config is ignored. |

The tests are in [`src/tests/properties.rs`](../src/tests/properties.rs).

## Neither

Whether tree-sitter reads a language correctly, and whether a rule is a good rule, are not invariants of this code. The examples in the other tests cover them.

## When a proof fails

Run it on your machine:

```sh
cargo install --locked kani-verifier
cargo kani setup
cargo kani
```

Kani names the assertion that fails. Decide first whether the code or the invariant is wrong. When the invariant is meant to change, change the proof and this page together.
