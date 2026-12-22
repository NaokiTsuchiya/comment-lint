# comment-lint

Lint and list code comments. One binary, no runtime.

It reads PHP, TypeScript, JavaScript, YAML, HCL (Terraform) and TOML with tree-sitter, so a `#` or `//` inside a string, heredoc or template is not a comment.

The default stance: a comment is allowed only when it is a short constraint next to code, a short note on a literal value, or something a tool reads. There is no inline ignore.

## Install

```sh
cargo install --git https://github.com/NaokiTsuchiya/comment-lint
```

## Usage

```sh
comment-lint check                        # every file git knows under the current directory
comment-lint check src --format github    # annotations for GitHub Actions
comment-lint check --changed-since origin/main
comment-lint list --changed-since origin/main --format json
comment-lint explain trailing-note
```

`check` exits with 0 when clean, 1 on violations and 2 on a usage, config, read or write error. A reader that closes the output early, as in `comment-lint check | head`, does not change the exit code.

`list` prints the comments that are left for a person to judge: tool directives and allowed trailing notes are left out unless `--all` is given.

`--changed-since REF` keeps only comments on lines added or changed since the merge base with `REF`, untracked files included.

Paths are names of files or directories, not patterns: `app/[id]/page.tsx` is that one file. A path that does not exist is an error with exit code 2, and the other paths are still read. To leave files out, set `exclude` in the configuration.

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
- `errors` holds the paths that were not read in full. `kind` is `syntax` for a syntax error, which leaves the exit code alone, or `read` for a path that does not exist or cannot be read, which makes it 2. The same errors go to stderr.
- `message` is for people and its wording may change. Use `rule` and `kind` in scripts.
- New versions may add properties. A usage or config error prints no JSON.

The JSON Schemas are [`schema/check.schema.json`](schema/check.schema.json) and [`schema/list.schema.json`](schema/list.schema.json).

## Rules

| Rule | Reports | Default |
| --- | --- | --- |
| `block-comment` | `/* */` comments | on |
| `docblock` | a `/** */` comment with prose or a tag outside the allowed list (PHP, JS, TS) | on |
| `file-header` | a comment before the first code, detached by a blank line | on |
| `max-lines` | a run of standalone line comments longer than `max` | on, 2 lines |
| `required-pattern` | a run of standalone line comments in which no line matches `pattern` | off until set |
| `forbidden-pattern` | a comment that matches one of `patterns` | off until set |
| `trailing-note` | a trailing comment that does not follow a string or number literal, or is too long | on, 60 characters |

Tool directives (`@ts-expect-error`, `biome-ignore`, `eslint-disable`, `@phpstan-ignore`, `tflint-ignore:`, `trivy:ignore`, `renovate:` and others) are exempt from every rule but `forbidden-pattern`. The comment lines right above a directive are its reason: they are held to `max-lines` only.

## Configuration

`comment-lint.toml` or `.comment-lint.toml` in the current directory, or `--config FILE`. Unknown keys are errors. Patterns use the [regex](https://docs.rs/regex) syntax (no look-around).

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
patterns = ['\b(previously|formerly|used to)\b']
except = ['used to it']

[rules.trailing-note]
max-length = 60
forbidden = ['\.$']

[[rules.trailing-note.allow]]
code = '^\s*(-\s+)?uses:\s*\S+@[0-9a-f]{40}\s*$'
text = '^v?\d+(\.\d+)*$'
message = "only a version goes next to a pinned action"

[rules.docblock]
tags = ["param", "return", "var", "throws", "template", "phpstan-*", "psalm-*"]

[rules.block-comment]
enabled = false
```

Every rule takes `enabled` and `message`. `comment-lint explain` lists the rules and `comment-lint explain RULE` shows the options of one.

## Development

```sh
cargo test
cargo llvm-cov --fail-under-lines 97
cargo mutants
cargo deny check advisories bans sources
mise run lint:jactionlint
gh actions-lock --no-narrow
```

- `tests/properties.rs` holds property tests with a fixed seed.
- CI fails on a mutant that no test catches.
- `rust-toolchain.toml` pins the toolchain. `rust-version` in `Cargo.toml` is the oldest toolchain CI builds with.
- Dependabot updates actions together with `.github/workflows/actions.lock`. After a manual change to a `uses:` line, run `gh actions-lock --no-narrow`.
- Renovate updates crates, the toolchain and the tools in `.mise.toml`.
- Pull requests are squashed. The title follows Conventional Commits, because release-please reads it.
- Release archives hold `THIRD-PARTY-LICENSES.html`, generated with `cargo about`. A new license has to be accepted in `about.toml`.

## License

MIT
