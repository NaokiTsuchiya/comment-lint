# comment-lint

Lint and list comments in source code and config files. One binary, no runtime.

It reads the [supported languages](#languages) with a parser, so a `#` or `//` inside a string, heredoc or template is not a comment. A Dockerfile is read by Docker's own rule for comments.

The default stance: a comment is allowed only when it is a short constraint next to code, a short note on a literal value, or something a tool reads. There is no inline ignore.

## Install

Download a binary for Linux, macOS or Windows from the [latest release](https://github.com/NaokiTsuchiya/comment-lint/releases/latest), or use the GitHub CLI:

```sh
gh release download --repo NaokiTsuchiya/comment-lint --pattern 'comment-lint-aarch64-apple-darwin.tar.gz'
gh attestation verify comment-lint-aarch64-apple-darwin.tar.gz --repo NaokiTsuchiya/comment-lint
tar xzf comment-lint-aarch64-apple-darwin.tar.gz comment-lint
```

With [mise](https://mise.jdx.dev/dev-tools/backends/github.html):

```sh
mise use github:NaokiTsuchiya/comment-lint
```

From source, with Rust 1.98 or later:

<!-- x-release-please-start-version -->
```sh
cargo install --locked --git https://github.com/NaokiTsuchiya/comment-lint --tag v0.4.0
```
<!-- x-release-please-end -->

## Usage

```sh
comment-lint check                        # every file git knows under the current directory
comment-lint check src --format github    # annotations for GitHub Actions
comment-lint check --changed-since origin/main
comment-lint list --changed-since origin/main --format json
comment-lint explain trailing-note
```

`check` exits with 0 when clean, 1 on violations and 2 on a usage, config, read or write error, or when a [syntax error](#syntax-errors) hides comments. A reader that closes the output early, as in `comment-lint check | head`, does not change the exit code.

`--format github` prints an annotation for each violation, a warning for a file with a syntax error, and an error for a path that cannot be read or a file with [unread comments](#syntax-errors).

`list` prints the comments that are left for a person to judge: tool directives, allowed trailing notes and docblocks that hold only types are left out unless `--all` is given. Line comments on consecutive lines, with no code before them, are one comment, as `check` counts them for `max-lines`.

A docblock (PHP, JS, TS) holds only types when no words follow the types and names of its tags: `@param int $cents` and `@return list<string>` are left out, and `@param int $cents never negative` is listed. A tag without anything after it, such as `@internal`, says no more than its name and counts the same way. A docblock with a tag that `docblock` reports is always listed.

`--changed-since REF` keeps only comments on lines added or changed since the merge base with `REF`, untracked files included. A comment of several lines is kept whole when one of its lines changed. Files without such lines are not read, so a syntax error in them is not reported.

Paths are names of files or directories, not patterns: `app/[id]/page.tsx` is that one file. A path that does not exist is an error with exit code 2, and the other paths are still read. A symbolic link to a file is read only when it is named itself. To leave files out, set `exclude` in the configuration.

### Syntax errors

A syntax error is a warning on stderr. It can also come from valid code that the parser does not know yet. In JavaScript and TypeScript, reading often stops at the first error. The exit code is 2 when the file has a line that starts like a comment and was not read as one, because a violation may hide there:

```console
comment-lint: a.sh: syntax error, lines that look like comments were not read: 3, 8
```

With `--changed-since`, only added or changed lines count. The check looks at the start of a line: it does not see an unread comment after code, and it takes a `#` line in an unread string for a comment. A file that cannot be fixed can be left out with `exclude`.

### JSON output

`--format json` prints one object. `check` fills `violations`, `list` fills `comments`, and both always have `errors`:

```json
{
  "violations": [
    {
      "path": "a.php",
      "line": 3,
      "end_line": 5,
      "column": 1,
      "rule": "max-lines",
      "message": "comments are limited to 2 lines"
    }
  ],
  "errors": [
    {
      "path": "broken.php",
      "kind": "syntax",
      "message": "syntax error, comments may be incomplete"
    }
  ]
}
```

- `line`, `end_line` and `column` start at 1. `column` counts Unicode scalar values, not bytes or UTF-16 code units.
- `errors` holds the paths that were not read in full. `kind` is `syntax` for a syntax error, which leaves the exit code alone, `unread` for a syntax error with lines that look like comments and were not read, listed in `lines`, or `read` for a path that does not exist or cannot be read. The last two make the exit code 2. The same errors go to stderr.
- `message` is for people and its wording may change. Use `rule` and `kind` in scripts.
- New versions may add properties. A usage or config error prints no JSON.

The JSON Schemas are [`schema/check.schema.json`](schema/check.schema.json) and [`schema/list.schema.json`](schema/list.schema.json).

## Languages

| Language | Files |
| --- | --- |
| PHP | `*.php` |
| TypeScript | `*.ts`, `*.mts`, `*.cts`, `*.tsx` |
| JavaScript | `*.js`, `*.mjs`, `*.cjs`, `*.jsx` |
| Python | `*.py`, `*.pyi` |
| Rust | `*.rs` |
| YAML | `*.yml`, `*.yaml` |
| HCL | `*.tf`, `*.hcl`, `*.tfvars` |
| TOML | `*.toml` |
| Shell | `*.sh`, `*.bash` |
| Dockerfile | `Dockerfile`, `Containerfile`, either with a suffix as in `Dockerfile.dev`, `*.dockerfile`, `*.containerfile` |

Other files are skipped.

A shell script is read as Bash. The `#!` on its first line is not a comment. A script is found by its extension only, so one named `bin/setup` is not read.

A Python docstring is a string, not a comment. An [inline script metadata](https://packaging.python.org/en/latest/specifications/inline-script-metadata/) block, from `# /// script` to `# ///`, is one tool directive.

Consecutive `///` lines in Rust are one doc comment, and so are `//!` lines.

In a Dockerfile, a comment is a line that starts with `#`, also between the lines of one instruction. Docker hands the rest of `RUN make # note` to the shell, so that note is not read, and neither is the body of a heredoc such as `RUN <<EOF`.

## Rules

[`tests/examples.md`](tests/examples.md) shows, with ❌ and ✅ side by side, which comments are reported and why, doc comments first.

| Rule | Reports | Default |
| --- | --- | --- |
| `block-comment` | `/* */` comments, except [among JSX children](#comments-in-jsx) | on |
| `docblock` | a `/** */` comment with prose or a tag outside the allowed list (PHP, JS, TS), or [any doc comment in Rust](#doc-comments-in-rust) | on |
| `file-header` | a comment before the first code, detached by a blank line | on |
| `max-lines` | a run of standalone line comments longer than `max` | on, 2 lines |
| `required-pattern` | a run of standalone line comments in which no line matches `pattern` | off until set |
| `forbidden-pattern` | a comment that matches one of `patterns` | off until set |
| `trailing-note` | a trailing comment that does not follow a string, number or date literal, or is too long, except [in GitHub Actions](#comments-in-github-actions) | on, 60 characters |

### Tool directives

A comment that a tool reads is exempt from every rule but `forbidden-pattern`. These are built in, wherever they are written:

| For | Tool | Directives |
| --- | --- | --- |
| GitHub Actions | arbitre, actionlint | `arbitre ignore=`, `actionlint ignore=`, `jactionlint ignore=` |
|  | zizmor | `zizmor: ignore[...]` |
| Terraform | TFLint | `tflint-ignore:`, `tflint-ignore-file:` |
|  | Trivy, tfsec | `trivy:ignore`, `tfsec:ignore` |
|  | Checkov | `checkov:skip=` |
| Dockerfile | BuildKit | `syntax=docker/dockerfile:1`, `escape=\`, `check=skip=all` |
|  | hadolint | `hadolint ignore=`, `hadolint global ignore=`, `hadolint shell=` |
| Shell | ShellCheck | `shellcheck disable=`, `shellcheck enable=`, `shellcheck external-sources=`, `shellcheck source=`, `shellcheck source-path=`, `shellcheck shell=` |
| YAML, TOML | yamllint | `yamllint disable`, `yamllint enable` |
|  | Language servers | `yaml-language-server:`, `#:schema` |
| JavaScript, TypeScript | TypeScript | `@ts-expect-error`, `@ts-ignore`, `@ts-nocheck`, `@ts-check`, `/// <reference`, `/// <amd-` |
|  | Biome | `biome-ignore`, `biome-ignore-all`, `biome-ignore-start`, `biome-ignore-end` |
|  | ESLint, Oxlint | `eslint-disable`, `eslint-enable`, `eslint-env`, `oxlint-disable`, `oxlint-enable` |
|  | Prettier | `prettier-ignore` |
|  | Istanbul, c8, V8 | `istanbul ignore`, `c8 ignore`, `v8 ignore` |
|  | Jest, Vitest | `@jest-environment`, `@jest-config`, `@vitest-environment`, `@vitest-config` |
|  | Bundlers | `@__PURE__`, `@__NO_SIDE_EFFECTS__`, `webpackChunkName:`, `turbopackIgnore:`, `@vite-ignore` |
|  | JSX | `@jsx`, `@jsxRuntime`, `@jsxImportSource`, `@jsxFrag` |
| PHP | PHPStan | `@phpstan-ignore` |
|  | Psalm, Phan | `@psalm-suppress`, `@phan-suppress` |
|  | Mago | `@mago-ignore`, `@mago-expect` |
|  | PHP_CodeSniffer | `phpcs:ignore`, `phpcs:disable`, `phpcs:enable` |
|  | PHPUnit | `@codeCoverageIgnore` |
| Python | Ruff, Flake8 | `noqa`, `ruff: noqa`, `flake8: noqa`, `ruff: ignore[...]`, `ruff: file-ignore[...]`, `ruff: disable[...]`, `ruff: enable[...]` |
|  | isort | `isort: skip`, `isort: skip_file`, `isort: on`, `isort: off`, `isort: split` |
|  | Black, YAPF | `fmt: on`, `fmt: off`, `fmt: skip`, `yapf: disable`, `yapf: enable` |
|  | Type checkers | `type: ignore`, `ty: ignore`, `pyright: ignore`, `pyright: strict`, `pyrefly: ignore`, `mypy: disable-error-code=` |
|  | Pylint | `pylint: disable=`, `pylint: enable=`, `pylint: disable-next=`, `pylint: skip-file` |
|  | coverage.py | `pragma: no cover`, `pragma: no branch` |
|  | Bandit | `nosec` |
|  | Encoding | `-*- coding: utf-8 -*-`, `coding: utf-8` |
| Any | Renovate | `renovate:` |
|  | JetBrains IDEs | `noinspection` |

In a docblock with other tags, the line of a directive such as `@codeCoverageIgnore` is left out of `docblock`, and the other lines are still checked. The comment lines right above a directive are its reason: they are held to `max-lines` only.

A directive is built in only when its text cannot be mistaken for prose. ESLint's `/* global window */` is not built in, because `// global options` reads the same way. A license line such as `SPDX-License-Identifier: MIT` is not either: it is a file header by choice. `directives.extra` adds them, for every comment that matches:

```toml
[directives]
extra = ['^globals? ', '^SPDX-License-Identifier:']
```

### Comments in GitHub Actions

Two kinds of trailing comments in YAML need no config:

```yml
permissions:
  contents: write # push the release tag
steps:
  - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
```

- The version next to an action pinned to a full commit SHA. arbitre, Renovate and Dependabot read and update it. It has to be a version, such as `v7`, `7.0.1` or `prefix-v7.0.1`, and a directive may follow it, as in `# v7.0.1 # zizmor: ignore[unpinned-uses]`. `list` leaves it out.
- The reason for a permission. It is a note like one on a literal: `max-length` and `forbidden` apply, and `list` shows it.

An entry of `trailing-note.allow` whose `code` matches the line comes first, so it can ask for a stricter form.

### Comments in JSX

Among the children of an element, `{/* */}` is the way to write a comment. It is held to the rules for line comments (`max-lines`, `required-pattern`, `trailing-note`) instead of `block-comment`:

```tsx
<ul>
  {/* the order must match the API */}
  {items}
</ul>
```

`/* */` in an attribute or next to an expression, as in `{items /* note */}`, is still a block comment.

### Doc comments in Rust

Rust doc comments (`///`, `//!`, `/** */`, `/*! */`) have no tags, so `docblock` reports all of them, whatever its `tags` say. Where they are needed, as in a public API or in the help text that clap builds from them, switch the rule off:

```toml
[[overrides]]
files = ["crates/api/src/**", "src/cli.rs"]
disable = ["docblock"]
```

They are not counted by `max-lines` there either.

## Configuration

The nearest `comment-lint.toml` or `.comment-lint.toml`, searched from the current directory up to the root of the git repository, or `--config FILE`. Only one file is read: files are not merged, and a file below the current directory is not used.

`exclude` and `overrides.files` globs are relative to the directory of the config file that was found. With `--config FILE` they are relative to the root of the repository, wherever `FILE` is.

Unknown keys are errors. Patterns use the [regex](https://docs.rs/regex) syntax (no look-around).

```toml
exclude = ["**/.terraform.lock.hcl"]

[directives]
extra = ['^mytool:']

[rules.max-lines]
max = 2

[rules.required-pattern]
pattern = '\b(must not|do not|never)\b'
message = "say what must not change, and why"

[rules.forbidden-pattern]
patterns = [
  '\b(previously|formerly|used to)\b',
  { pattern = '\bTODO\b', except = ['TODO\(#\d+\):'], message = "write TODO(#issue): so the task can be found" },
]
except = ['used to it']

[rules.trailing-note]
max-length = 60
forbidden = ['\.$']

[[rules.trailing-note.allow]]
code = '^\s*runs-on:'
text = '^\d+ cores$'
message = "only the size goes next to a runner"

[rules.docblock]
tags = ["param", "return", "var", "throws", "template", "phpstan-*", "psalm-*"]
no-description = ["param", "return"]

[rules.block-comment]
enabled = false

[[overrides]]
files = ["packages/*/src/**", "**/*.d.ts"]
disable = ["docblock"]
```

Every rule takes `enabled` and `message`. `comment-lint explain` lists the rules and `comment-lint explain RULE` shows the options of one.

An entry of `forbidden-pattern.patterns` is a regex, or a table with `pattern` and, for that pattern alone, its own `message` and `except`. The `except` of the rule applies to every entry, and its `message` to the entries that have none. A comment is reported once, with the message of the first entry that matches.

`docblock.no-description` names the tags that may hold a type and a name only, so that `@param int $cents never negative` is reported while `@deprecated use Money instead` is not. It is empty by default and takes the tags that hold a type: `param`, `param-out`, `return`, `returns`, `var`, `throws`, `type`, `prop`, `property`, `property-read` and `property-write`, and all but `type` also with `phpstan-`, `psalm-` or `phan-` before the name.

`[[overrides]]` switches the rules in `disable` off for the files that match one of `files`. The other rules still apply to those files, so a header that `file-header` no longer reports is still held to `max-lines`. A file that matches several entries has the rules of all of them switched off. `list` follows the same entries: where `trailing-note` is off, it keeps the notes that `allow` would leave out.

## Development

```sh
cargo test
cargo llvm-cov --fail-under-lines 100
cargo mutants
cargo kani
cargo deny check advisories bans sources
mise run lint:arbitre
gh actions-lock --no-narrow
```

- Rust code has no comments. Say it with a name or a test. A limit from outside the code that neither can show is one line that starts with `// constraint: `. `comment-lint.toml` enforces this in CI.
- `src/tests/properties.rs` holds property tests with a fixed seed.
- A pull request fails on a mutant in the lines it changes that no test catches. Snapshots, property tests and the tests of every short input do not count: `.cargo/mutants.toml` leaves them out. The `Mutants` workflow tries every mutant once a day, in four shards, and opens an issue when one is not caught.
- [`docs/invariants.md`](docs/invariants.md) explains what must stay true whatever the input is. The `proofs.rs` files prove the part behind `--changed-since` and the grouping of comments into runs with [Kani](https://model-checking.github.io/kani/). To run the proofs, install it with `cargo install --locked kani-verifier` and `cargo kani setup`.
- `tests/cli` runs the built binary in temporary repositories. A pull request also runs it with the release build of every target. Three kinds of files hold its cases, and the expected output is generated: run `INSTA_UPDATE=always cargo test --test cli` and read the diff. Without the variable, a test fails when the tool prints anything else than the files say.
  - `tests/examples.md` is the page of what is reported and what is not. To add an example, write its title, the reason and the code. In an example with two code blocks, the first is the config. A new language or rule needs an example there.
  - `tests/cases` holds one directory per behavior of the command line, such as the search for the config. The directory is the repository, and its `README.md` shows the commands and what they print. To add a case, write the files and the `$ comment-lint` lines in a `console` block. In `app$ comment-lint check`, the command runs in `app`.
  - `tests/corpus` holds one longer sample file per language, and `tests/snapshots` what `check` and `list` report for each.
- A test in `tests/cli/main.rs` is for what files cannot show: a history in git, a symbolic link, a closed stdout, or an error message of the system.
- The `Random seed` workflow runs the property tests every day with a new seed. When it fails, it opens an issue with the command that repeats the run.
- CI compares the comments found in about 17,000 real files with other parsers. The `Parsers` workflow does it once a week too. [`compare/README.md`](compare/README.md) explains it.
- `rust-toolchain.toml` pins the toolchain. `rust-version` in `Cargo.toml` is the oldest toolchain CI builds with.
- Renovate updates crates, the toolchain, the tools in `.mise.toml`, and actions together with `.github/workflows/actions.lock`. After a manual change to a `uses:` line, run `gh actions-lock --no-narrow`.
- Pull requests are squashed. The title follows Conventional Commits, because release-please reads it.
- Release archives hold `THIRD-PARTY-LICENSES.html`, generated with `cargo about`. A new license has to be accepted in `about.toml`.

## License

MIT
