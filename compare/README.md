# Comparison with other parsers

Checks on real files that comment-lint finds the same comments as another parser of the language. A difference means that a rule can miss a comment, or report something that is none.

```sh
cargo build --release
npm ci --ignore-scripts --prefix compare/js
python3 compare/compare.py target/release/comment-lint
```

It needs Python 3.12, Node.js, PHP 8, Go and Cargo, and takes about half a minute after the downloads. CI runs it on every pull request, which is how it notices a grammar update that reads less. The `Parsers` workflow also runs it once a week and opens an issue when it fails.

| Language | Compared with |
| --- | --- |
| PHP | `token_get_all` of PHP |
| TypeScript, JavaScript | the TypeScript compiler |
| Python | `tokenize` of Python |
| Rust | the lexer of rustc |
| YAML | `yaml` for JavaScript |
| HCL | HashiCorp's own parser |
| TOML | go-toml |
| Shell | the parser of shfmt |

- Dockerfiles are not compared: BuildKit does not report the comments it skips.
- The lines that hold a comment are compared, not the text or the column.
- `corpus.txt` lists the archives the files come from, with their SHA-256. The files stay the same, so a new difference comes from a change in this repository. To add an archive, add a line.
- A file is left out when it is not UTF-8, or when the other parser finds an error in it. `tokenize` of Python 3.14 fails on a valid file with a `MemoryError`: the log names such files.
- A valid file in which comment-lint reports a syntax error does not fail the run by itself. The last two columns of the table count these files and the comment lines that are lost there. The run fails when a number is above `UNREAD_AT_MOST` in `compare.py`. Lower the limit when a number goes down.
