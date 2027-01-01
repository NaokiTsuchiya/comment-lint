# Invariants

What must stay true in comment-lint whatever the input is, and what breaks when it does not.

An invariant is **proved**, **tried on every short input**, or **tested**. A proof covers every possible value within the limits written next to it. Trying every short input leaves no gap up to its length, and says nothing about longer ones. A test tries random inputs: at least 200 per invariant on a pull request, and 10,000 with a new seed every day.

## Proved: which lines `--changed-since` looks at

The diff is reduced to ranges of added lines. Adding lines 3, 4 and 12 gives `3-4` and `12-12`. A mistake here hides a violation without any message.

| Invariant | Example | If it breaks |
| --- | --- | --- |
| **An added line is recorded, and no other line is.** The ranges stay in order and never overlap. | After `3-4`, adding 5 gives `3-5`. Adding 12 gives `3-4` and `12-12`. | A new comment is skipped, or an old one is reported. |
| **A comment is checked exactly when one of its lines was added.** | With `3-5` recorded, a comment on lines 5 to 8 is checked. One on lines 6 to 8 is not. | The same. |
| **An octal escape is read back as the byte git wrote.** Anything that is not such an escape is refused. | `\177` is the byte 127. `\399` is refused. | A file with a control character in its name is skipped. |

Limits:

- The first two are proved for every line number, starting from at most two recorded ranges. The code only looks at the last range when it adds a line, so more ranges should make no difference, but that is reasoning and not part of the proof.
- The first one relies on the added lines coming from top to bottom. The next table proves that inside a hunk. That the hunks of a file come in order is up to git.

## Proved: where a line in a hunk is

| Invariant | Example | If it breaks |
| --- | --- | --- |
| **The number of an added line lies in the range that the hunk header announces, and grows from line to line.** | `@@ -9,2 +10,3 @@` can only add lines 10, 11 and 12. | `--changed-since` checks the wrong lines. |

This holds for a hunk of any length. Splitting the text of the diff into files and headers is tested, not proved.

## Proved: which comments form a run

`max-lines`, `required-pattern` and `file-header` look at line comments that follow each other as one run. [The diagram below](#collecting-comments-into-runs) shows how runs start and end.

| Invariant | Example | If it breaks |
| --- | --- | --- |
| **Every line comment that is read is in exactly one run.** No run is empty, and none is left open at the end of a file. | A comment on the last line of a file is checked too. | A comment is skipped, or reported twice. |
| **A run is a header exactly when a blank line or the end of the file ends it before any code.** | A comment below the first line of code is never a header. | `file-header` reports an ordinary comment, or misses a header. |

These hold for a file of any length, because the proof takes one step from any point in any file. Deciding what a line is, such as code or a tool directive, is tested, not proved.

## Proved: where a Dockerfile has comments

A `#` line is a comment everywhere but in a heredoc, so the reader has to know when a heredoc is open. [The diagram below](#reading-a-dockerfile) shows how.

| Invariant | Example | If it breaks |
| --- | --- | --- |
| **A heredoc is open exactly until each one that the instruction announced has ended.** | After `RUN <<A <<B`, comments start again below the line `B` that follows `A`. | A line of a script is reported, or every comment below is skipped. |
| **A comment or a blank line never ends an instruction.** | The instruction goes on below a comment between lines that end with `\`. | A heredoc is missed. |

These hold for a Dockerfile of any length. Finding the heredocs in the text of an instruction is tested, not proved.

The proofs are in [`src/git/proofs.rs`](../src/git/proofs.rs), [`src/run_state/proofs.rs`](../src/run_state/proofs.rs) and [`src/dockerfile/proofs.rs`](../src/dockerfile/proofs.rs). [Kani](https://model-checking.github.io/kani/) checks them on every pull request.

## Tried on every short input: what the proofs take for granted

| Invariant | Tried on | If it breaks |
| --- | --- | --- |
| **The lines that git reports as added are the ones that `--changed-since` looks at.** | The real git, with every way to keep, change, delete or add to each line of a four-line file, with and without a line break at the end. | `--changed-since` checks the wrong lines. |
| **A changed file is found whatever its name is.** | The real git, with every ASCII character but `/` in a name. Not on Windows. | The file is skipped. |
| **Each line of a file is taken for what it is**, so runs start and end as [the diagram below](#collecting-comments-into-runs) says. | Every TypeScript file of up to five lines made of seven kinds of line, with and without `#!` above them. | A run is cut in the wrong place, or gets the wrong rule. |
| **Taking the comments out of a file leaves the code and every line break.** | Every text of up to four characters with two comments anywhere, in the order of the file. | A comment is taken for code, or the other way round. |

The tests are in [`tests/cli/main.rs`](../tests/cli/main.rs), [`src/tests/exhaustive.rs`](../src/tests/exhaustive.rs) and [`src/rules/tests.rs`](../src/rules/tests.rs).

## Tested: everything around it

| Invariant | If it breaks | Test |
| --- | --- | --- |
| The ranges read from a diff are the lines that were added, also when a line looks like a diff header or a file name needs quotes. | `--changed-since` checks the wrong lines. | `added_ranges_match_the_rendered_diff` |
| Comments come in the order of the file, and each position lies inside the file. | A report points at the wrong place. | `extraction_holds_its_invariants_on_any_input` |
| Text in a string is never a comment. | `"# not a comment"` is reported. | `strings_never_hold_comments` |
| A violation starts where a comment starts, and violations are in the order of the file. | A report points at code. | `violations_point_at_comments_in_order` |
| A line comment on a line of its own belongs to exactly one run of comments, unless it is a tool directive. A run has no gaps. | `max-lines` counts wrong, or a comment is reported twice. | `runs_hold_each_standalone_line_comment_once` |
| A rule that is switched off reports nothing. | The config is ignored. | `disabled_rules_report_nothing` |
| `max-lines` reports a run exactly when it is longer than the limit, once, at its first line. | A long comment is missed, or a short one is reported. | `runs_longer_than_max_are_reported_once_at_their_first_line` |
| `required-pattern` reports a run exactly when none of its lines has the pattern. | A comment that has the pattern is reported, or one without it is missed. | `a_run_needs_one_line_with_the_required_pattern` |
| `file-header` reports a comment exactly when it comes before any code and a blank line follows it. | An ordinary comment is reported, or a header is missed. | `only_comments_before_code_and_a_blank_line_are_headers` |
| `trailing-note` counts the length of a note in characters, not in bytes. | A short note in Japanese is reported. | `notes_are_limited_by_characters` |
| `forbidden-pattern` excuses a match only inside an exception. | One excused word hides a forbidden one next to it. | `forbidden_words_are_excused_only_inside_an_exception` |
| A docblock tag goes on over several lines until its brackets are closed, and prose below it is still reported. | A type that spans lines is reported as prose, or prose is taken for a type. | `tags_with_balanced_brackets_span_lines` |

The tests are in [`src/tests/properties.rs`](../src/tests/properties.rs). A test fails when this table and that file do not name the same ones.

## Neither

Whether tree-sitter or Oxc reads a language correctly, and whether a rule is a good rule, are not invariants of this code. The examples in the other tests cover them.

## State diagrams

Three parts of the code read their input line by line and remember where they are. Every state and transition has an id, as in [ALPS](https://datatracker.ietf.org/doc/html/draft-amundsen-richardson-foster-alps): states start with a capital letter, transitions with a small one. The diagram and the tables use the same ids. An id in small letters is also an anchor: [`invariants.md#inhunk`](#inhunk) links to `InHunk`. Input that no transition names changes nothing.

### Reading a diff

Only a `+` line in `InHunk` counts as added, so a line of code that looks like a diff header changes nothing. A hunk ends after the number of lines its header gives, not at a line that looks like the next header.

```mermaid
stateDiagram-v2
    [*] --> NoFile
    NoFile --> InFile: openFile
    InFile --> NoFile: leaveFile
    InFile --> InHunk: openHunk
    InHunk --> InHunk: recordLine, passLine, skipLine
    InHunk --> InFile: closeHunk
```

| State | Meaning |
| --- | --- |
| <a id="nofile"></a>`NoFile` | No file to record lines for: at the start, between files, and in a deleted file. |
| <a id="infile"></a>`InFile` | The name of the file is known, and no hunk is open. |
| <a id="inhunk"></a>`InHunk` | Some of the new lines that the hunk header announced are still to be read. |

| Transition | From → to | When | What is done |
| --- | --- | --- | --- |
| <a id="openfile"></a>`openFile` | `NoFile` → `InFile` | `+++` with a file name. `+++ /dev/null`, a deleted file, is not one. | Remember the name. |
| <a id="leavefile"></a>`leaveFile` | `InFile` → `NoFile` | `diff --git` | Forget the name. |
| <a id="openhunk"></a>`openHunk` | `InFile` → `InHunk` | `@@` with at least one new line | Take the first line number and the number of lines. |
| <a id="recordline"></a>`recordLine` | `InHunk` → `InHunk` | `+` | Record the number, then go to the next one. |
| <a id="passline"></a>`passLine` | `InHunk` → `InHunk` | an unchanged line | Go to the next number. |
| <a id="skipline"></a>`skipLine` | `InHunk` → `InHunk` | `-`, or `\ No newline at end of file` | Nothing: the new file does not have this line. |
| <a id="closehunk"></a>`closeHunk` | `InHunk` → `InFile` | all new lines are read | Nothing. |

The code is `parse_added` in [`src/git.rs`](../src/git.rs).

### Collecting comments into runs

Line comments on lines of their own that follow each other form a run. `max-lines`, `required-pattern` and `file-header` look at a run as a whole, and the transition that ends the run decides which of them do.

```mermaid
stateDiagram-v2
    [*] --> BeforeCode
    BeforeCode --> RunBeforeCode: startRun
    AfterCode --> RunAfterCode: startRun
    RunBeforeCode --> RunBeforeCode: extendRun
    RunAfterCode --> RunAfterCode: extendRun
    RunBeforeCode --> BeforeCode: endAsHeader
    RunBeforeCode --> BeforeCode: endAsReason
    RunAfterCode --> AfterCode: endAsReason
    RunBeforeCode --> BeforeCode: endAsOrdinary
    RunAfterCode --> AfterCode: endAsOrdinary
    BeforeCode --> AfterCode: reachCode
    RunBeforeCode --> AfterCode: reachCode
```

| State | Meaning |
| --- | --- |
| <a id="beforecode"></a>`BeforeCode` | No code yet, no open run. |
| <a id="runbeforecode"></a>`RunBeforeCode` | No code yet, a run is open. |
| <a id="aftercode"></a>`AfterCode` | There was code, no open run. |
| <a id="runaftercode"></a>`RunAfterCode` | There was code, a run is open. |

| Transition | From → to | When | What is done |
| --- | --- | --- | --- |
| <a id="startrun"></a>`startRun` | `BeforeCode` → `RunBeforeCode`<br>`AfterCode` → `RunAfterCode` | a line comment | Open a run with it. |
| <a id="extendrun"></a>`extendRun` | `RunBeforeCode` → `RunBeforeCode`<br>`RunAfterCode` → `RunAfterCode` | a line comment on the next line | Add it to the run. |
| <a id="endasheader"></a>`endAsHeader` | `RunBeforeCode` → `BeforeCode` | a blank line or the end of the file | Check the run with `file-header`, or like `endAsOrdinary` when that rule is off. |
| <a id="endasreason"></a>`endAsReason` | `RunBeforeCode` → `BeforeCode`<br>`RunAfterCode` → `AfterCode` | a tool directive | Check the run with `max-lines` only. |
| <a id="endasordinary"></a>`endAsOrdinary` | `RunBeforeCode` → `BeforeCode`<br>`RunAfterCode` → `AfterCode` | Before code: a block or doc comment, or an opening line such as `#!/bin/sh`, `<?php` or the `---` of YAML. After code: any other line, or the end of the file. | Check the run with `max-lines` and `required-pattern`. |
| <a id="reachcode"></a>`reachCode` | `BeforeCode` → `AfterCode`<br>`RunBeforeCode` → `AfterCode` | code, also with a trailing comment | End an open run like `endAsOrdinary`. |

The code is `State::next` in [`src/run_state.rs`](../src/run_state.rs), and its states have these ids. `endAsHeader`, `endAsReason` and `endAsOrdinary` are the variants of `End` there. A test fails when this diagram and the code differ. The diagram of the diff is drawn by hand.

### Reading a Dockerfile

```mermaid
stateDiagram-v2
    [*] --> Instruction
    Instruction --> Instruction: endInstruction
    Instruction --> Continued: continueLine
    Continued --> Continued: continueLine
    Continued --> Instruction: endInstruction
    Instruction --> Heredoc: openHeredocs
    Continued --> Heredoc: openHeredocs
    Heredoc --> Heredoc: endHeredoc
    Heredoc --> Instruction: endLastHeredoc
```

| State | Meaning |
| --- | --- |
| <a id="instruction"></a>`Instruction` | The next line of code starts an instruction. |
| <a id="continued"></a>`Continued` | The next line of code belongs to the same instruction. |
| <a id="heredoc"></a>`Heredoc` | Lines are the text of a heredoc. A file that ends here has a syntax error. |

| Transition | From → to | When | What is done |
| --- | --- | --- | --- |
| <a id="continueline"></a>`continueLine` | `Instruction` → `Continued`<br>`Continued` → `Continued` | code that ends with `\`, or with the character that `# escape=` sets | Add the line to the instruction. |
| <a id="endinstruction"></a>`endInstruction` | `Instruction` → `Instruction`<br>`Continued` → `Instruction` | other code, when the whole instruction announces no heredoc | Forget the instruction. |
| <a id="openheredocs"></a>`openHeredocs` | `Instruction` → `Heredoc`<br>`Continued` → `Heredoc` | other code, when the whole instruction announces heredocs | Remember their names in order. |
| <a id="endheredoc"></a>`endHeredoc` | `Heredoc` → `Heredoc` | the name of the first open heredoc, and others are open | Go to the next one. |
| <a id="endlastheredoc"></a>`endLastHeredoc` | `Heredoc` → `Instruction` | the name of the last open heredoc | Read comments again. |

The code is `State::next` in [`src/dockerfile.rs`](../src/dockerfile.rs), and its states have these ids. A test fails when this diagram and the code differ.

## When a proof fails

Run it on your machine:

```sh
cargo install --locked kani-verifier
cargo kani setup
cargo kani
```

Kani names the assertion that fails. Decide first whether the code or the invariant is wrong. When the invariant is meant to change, change the proof and this page together.
