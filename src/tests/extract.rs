use crate::extract::{Kind, extract};
use crate::language::Language;

fn found(source: &str, language: Language) -> Vec<(usize, Kind, bool, String)> {
    let extraction = extract(source, language);
    assert!(!extraction.syntax_error, "{source}");
    extraction
        .comments
        .into_iter()
        .map(|comment| (comment.line, comment.kind, comment.trailing, comment.text))
        .collect()
}

fn line(line: usize, text: &str) -> (usize, Kind, bool, String) {
    (line, Kind::Line, false, text.to_string())
}

fn trailing(line: usize, text: &str) -> (usize, Kind, bool, String) {
    (line, Kind::Line, true, text.to_string())
}

#[test]
fn every_grammar_loads() {
    for language in Language::ALL {
        assert!(extract("", language).comments.is_empty());
    }
}

#[test]
fn typescript() {
    let source = r#"// head
const a = "// not"; // tail
const b = `
  // inside template ${a /* expr */}
`;
const c = /\/\/ not/;
/* block */
/**
 * Doc.
 * @param x value
 */
function f(x: number) {}
"#;
    assert_eq!(
        found(source, Language::TypeScript),
        [
            line(1, "head"),
            trailing(2, "tail"),
            (4, Kind::Block, true, "expr".to_string()),
            (7, Kind::Block, false, "block".to_string()),
            (8, Kind::Doc, false, "Doc.\n@param x value".to_string()),
        ]
    );
}

#[test]
fn tsx_and_jsx() {
    let source = r#"const a = (
  <div title="// not">
    // text, not a comment
    {/* real */}
  </div>
);
"#;
    let expected = [(4, Kind::Block, false, "real".to_string())];
    assert_eq!(found(source, Language::Tsx), expected);
    assert_eq!(found(source, Language::JavaScript), expected);
}

#[test]
fn comments_among_jsx_children() {
    let source = r#"const a = (
  <>
    {/* own line */}
    <b>{/* after code */}</b>
    {/* one */ /* two */}
    {
      /* spread */
    }
    {/** doc */}
    {x /* after an expression */}
    <b c={/* attribute */ 1} {.../* props */ d} />
  </>
);
"#;
    let expected = [
        ("own line", false, true),
        ("after code", true, true),
        ("one", false, true),
        ("two", true, true),
        ("spread", false, true),
        ("doc", true, false),
        ("after an expression", true, false),
        ("attribute", true, false),
        ("props", true, false),
    ];
    for language in [Language::Tsx, Language::JavaScript] {
        let extraction = extract(source, language);
        assert!(!extraction.syntax_error);
        let found: Vec<(&str, bool, bool)> = extraction
            .comments
            .iter()
            .map(|comment| (comment.text.as_str(), comment.trailing, comment.jsx_child))
            .collect();
        assert_eq!(found, expected);
    }
}

#[test]
fn html_comments_in_scripts() {
    assert_eq!(
        found("<!-- open\na();\n<!-- closed -->\n", Language::JavaScript),
        [line(1, "open"), line(3, "closed")]
    );
}

#[test]
fn php() {
    let source = r#"<?php // open
# hash
#[Attribute(Attribute::TARGET_CLASS)]
final class A
{
    /** @var array<string, int> */
    private array $a = ['// not' => 1]; // tail
    public function f(): string
    {
        return <<<EOT
        // not
        # not
        EOT;
    }
}
"#;
    assert_eq!(
        found(source, Language::Php),
        [
            trailing(1, "open"),
            line(2, "hash"),
            (6, Kind::Doc, false, "@var array<string, int>".to_string()),
            trailing(7, "tail"),
        ]
    );
}

#[test]
fn php_heredoc_last_line_is_not_a_comment() {
    for body in [
        "x\n# not",
        "x\n  // not",
        "x\n/* not */",
        "x\n# not {$b} more",
    ] {
        let source = format!("<?php\n$a = <<<EOT\n{body}\nEOT;\n$c = \"{{$d}}\"; // real\n");
        assert_eq!(
            found(&source, Language::Php),
            [trailing(6, "real")],
            "{body}"
        );
    }
    let source = "<?php\n$a = <<<EOT\nx {$b->f(/* real */)}\nEOT;\n";
    assert_eq!(
        found(source, Language::Php),
        [(3, Kind::Block, true, "real".to_string())]
    );
}

#[test]
fn yaml() {
    let source = r#"# head
key: "a # not" # tail
url: http://example.com/#not
run: |
  # not
  echo "$x" # not
list:
  - a # item
"#;
    assert_eq!(
        found(source, Language::Yaml),
        [line(1, "head"), trailing(2, "tail"), trailing(8, "item")]
    );
}

#[test]
fn hcl() {
    let source = r#"# hash
// slash
resource "a" "b" {
  name = "x # not // not" # tail
  ttl  = "7776000s" // 90 days
  text = <<-EOT
    # not
    // not
  EOT
  /* block */
  tags = { a = "${var.a}#not" }
}
"#;
    assert_eq!(
        found(source, Language::Hcl),
        [
            line(1, "hash"),
            line(2, "slash"),
            trailing(4, "tail"),
            trailing(5, "90 days"),
            (10, Kind::Block, false, "block".to_string()),
        ]
    );
}

#[test]
fn toml() {
    let source = r#"# head
[tools]
node = "22" # lts
text = """
# not
"""
path = 'a # not'
"#;
    assert_eq!(
        found(source, Language::Toml),
        [line(1, "head"), trailing(3, "lts")]
    );
}

#[test]
fn shell() {
    let source = r##"#!/usr/bin/env bash
# head
set -eu # tail
a='# not' b="# not" c=$'# not'
echo "${a#x}" "$#" "${#a}" a#b
cat <<EOT
# not
EOT
if true; then
  # inner
  :
fi
"##;
    assert_eq!(
        found(source, Language::Shell),
        [line(2, "head"), trailing(3, "tail"), line(10, "inner")]
    );
    assert_eq!(
        found("# head\n#!/bin/sh\n", Language::Shell),
        [line(1, "head"), line(2, "!/bin/sh")]
    );
    assert_eq!(found("#!/bin/sh\n", Language::Yaml), [line(1, "!/bin/sh")]);
}

#[test]
fn python() {
    let source = r##"#!/usr/bin/env python3
# head
"""Docstring. # not"""
a = '# not'  # tail
b = f"# not {a  # inner
}"
def f():
    """
    # not
    """
    # body
    return a  #tight
"##;
    assert_eq!(
        found(source, Language::Python),
        [
            line(2, "head"),
            trailing(4, "tail"),
            trailing(5, "inner"),
            line(11, "body"),
            trailing(12, "tight")
        ]
    );
}

#[test]
fn python_script_metadata_is_one_comment() {
    let block = "# /// script\n# dependencies = [\n#   \"a\",\n# ]\n#\n# ///\n";
    let text = "/// script\ndependencies = [\n\"a\",\n]\n\n///";
    let source = format!("# before\n{block}# after\na = 1\n");
    let extraction = extract(&source, Language::Python);
    let [before, metadata, after] = &extraction.comments[..] else {
        panic!("{:?}", extraction.comments);
    };
    assert_eq!((before.line, before.end_line), (1, 1));
    assert_eq!((metadata.line, metadata.end_line), (2, 7));
    assert_eq!(metadata.text, text);
    assert_eq!(&source[metadata.span.clone()], block.trim_end());
    assert_eq!((after.line, after.end_line), (8, 8));

    assert_eq!(
        found(&block.replace('\n', "\r\n"), Language::Python),
        [line(1, text)]
    );
    let nested = "# /// script\n# ///\n# x\n# ///\n";
    assert_eq!(
        found(nested, Language::Python),
        [line(1, "/// script\n///\nx\n///")]
    );
    assert_eq!(found(block, Language::Toml).len(), 6);
}

#[test]
fn python_comments_that_are_not_script_metadata_stay_apart() {
    for source in [
        "# /// script\n# a\n",
        "# /// script\n# a\n\n# ///\n",
        "# /// script\n#a\n# ///\n",
        "# /// script\nx = 1  # a\n# ///\n",
        "# /// two words\n# a\n# ///\n",
        "#/// script\n# a\n# ///\n",
        "if x:\n    # /// script\n    # a\n    # ///\n    y\n",
        "if x:\n    y\n# /// script\n    # ///\n",
    ] {
        let comments = found(source, Language::Python);
        assert!(
            comments.iter().all(|(.., text)| !text.contains('\n')),
            "{source}"
        );
        assert_eq!(comments.len(), source.matches('#').count(), "{source}");
    }
}

fn doc(line: usize, text: &str) -> (usize, Kind, bool, String) {
    (line, Kind::Doc, false, text.to_string())
}

#[test]
fn rust() {
    let source = r###"#!/usr/bin/env run-cargo-script
#![allow(unused)]
// head
const A: &str = "// not"; // tail
const B: &str = r#"
// not " /* not */
"#;
/* block /* nested */ */
fn f<'a>(x: &'a str) {
    println!("{}", '/'); // inner
}
"###;
    assert_eq!(
        found(source, Language::Rust),
        [
            line(3, "head"),
            trailing(4, "tail"),
            (8, Kind::Block, false, "block /* nested */".to_string()),
            trailing(10, "inner"),
        ]
    );
}

#[test]
fn rust_doc_comments() {
    let source = "//! Crate.\n//!\n//! More.\n/// Item.\n/// ```\n/// // code\n/// ```\nfn f() {}\n\n/// Apart.\n\n/// Below.\n// plain\n/// After.\nfn g() {}\n";
    assert_eq!(
        found(source, Language::Rust),
        [
            doc(1, "Crate.\n\nMore."),
            doc(4, "Item.\n```\n// code\n```"),
            doc(10, "Apart."),
            doc(12, "Below."),
            line(13, "plain"),
            doc(14, "After."),
        ]
    );
    assert_eq!(
        found(
            "/*! Crate. */\n/** Item.\n * More.\n */\nfn f() {}\n",
            Language::Rust
        ),
        [doc(1, "Crate."), doc(2, "Item.\nMore.")]
    );
    assert_eq!(
        found(
            "struct A {\n    /// One.\r\n    /// Two.\r\n    a: u8, /// Next.\n    /// Own.\n    b: u8,\n}\n",
            Language::Rust
        ),
        [
            doc(2, "One.\nTwo."),
            (4, Kind::Doc, true, "Next.".to_string()),
            doc(5, "Own.")
        ]
    );
    let source = "/// One.\n/// Two.\nfn f() {}\n";
    let comment = &extract(source, Language::Rust).comments[0];
    assert_eq!((comment.line, comment.end_line, comment.column), (1, 2, 1));
    assert_eq!(&source[comment.span.clone()], "/// One.\n/// Two.");
}

#[test]
fn rust_comments_that_only_look_like_doc_comments() {
    assert_eq!(
        found("//// a\n//// b\nfn f() {}\n", Language::Rust),
        [line(1, "// a"), line(2, "// b")]
    );
    let block = |line: usize, text: &str| (line, Kind::Block, false, text.to_string());
    assert_eq!(
        found("/**/\n/*** a ***/\n/* ! */\nfn f() {}\n", Language::Rust),
        [block(1, ""), block(2, "* a **"), block(3, "!")]
    );
    assert_eq!(
        found("/// a\n//! b\n/*! c */\n", Language::JavaScript),
        [line(1, "/ a"), line(2, "! b"), block(3, "! c")]
    );
}

#[test]
fn dockerfile() {
    let source = r##"# syntax=docker/dockerfile:1
# head
FROM alpine AS base
	# indented
ENV A="# not" B='#fff' C=a#b
RUN apk add curl \
    # inner
    git # not

  && echo "# not" # not
LABEL a=1 # not
"##;
    assert_eq!(
        found(source, Language::Dockerfile),
        [
            line(1, "syntax=docker/dockerfile:1"),
            line(2, "head"),
            line(4, "indented"),
            line(7, "inner"),
        ]
    );
    assert_eq!(found("#", Language::Dockerfile), [line(1, "")]);
    assert_eq!(
        found("FROM a\r\n# 注記 \r\nRUN b\r\n", Language::Dockerfile),
        [line(2, "注記")]
    );
}

#[test]
fn dockerfile_heredocs_are_not_comments() {
    let body = |instruction: &str| format!("{instruction}\n# not\nEOT\n# after\n");
    for instruction in [
        "RUN <<EOT",
        "run cat <<EOT > /a",
        "RUN cat\t<<EOT",
        "COPY <<EOT /a",
        "ADD <<EOT /a",
        "ONBUILD RUN <<EOT",
        "RUN cat <<'EOT'",
        "RUN cat <<\"EOT\"",
        "RUN cat <<E\\OT",
        "RUN cat 3<<EOT",
        "RUN echo \\\" <<EOT",
        "RUN echo 'a\\' <<EOT",
        "RUN echo a \\\n\n  # inner\n  <<EOT",
        "RUN cat <<A <<EOT\n# not\nA",
        "RUN cat <<EOT\n\tEOT\n EOT\nEOTS",
        "RUN cat <<-EOT\n\t# not\n\t\tEOT\n# after\nRUN <<EOT",
    ] {
        let source = body(instruction);
        let comments = found(&source, Language::Dockerfile);
        let texts: Vec<&str> = comments.iter().map(|comment| &*comment.3).collect();
        assert_eq!(
            texts.iter().filter(|text| **text == "not").count(),
            0,
            "{source}"
        );
        assert_eq!(texts.last(), Some(&"after"), "{source}");
    }
    assert_eq!(
        found("RUN cat <<\"E T\"\n# not\nE T\n", Language::Dockerfile),
        []
    );
    assert_eq!(
        found("RUN cat <<-\"E\tT\"\n# not\n\tE\tT\n", Language::Dockerfile),
        []
    );
    assert_eq!(
        found("RUN cat <<EOT\r\n# not\r\nEOT\r\n", Language::Dockerfile),
        []
    );
    assert_eq!(found("RUN cat <<#E\n# not\n#E\n", Language::Dockerfile), []);
}

#[test]
fn dockerfile_heredocs_need_an_instruction_that_takes_them() {
    for instruction in [
        "CMD cat <<EOT",
        "ENV A=1 <<EOT",
        "RUNS <<EOT",
        "RUN cat <<<EOT",
        "RUN cat <<",
        "RUN cat <<-",
        "RUN cat a<<EOT",
        "RUN echo \"a <<EOT b\"",
        "RUN echo 'a <<EOT b'",
        "RUN echo \"a\\\" <<EOT\"",
        "RUN echo a\\\\\nLABEL <<EOT",
        "RUN echo a\nLABEL <<EOT",
    ] {
        let source = format!("{instruction}\n# comment\nEOT\n");
        let comments = found(&source, Language::Dockerfile);
        assert_eq!(comments.len(), 1, "{source}");
        assert_eq!(comments[0].3, "comment", "{source}");
    }
}

#[test]
fn dockerfile_heredocs_are_found_in_the_whole_instruction() {
    for source in [
        "RUN cat << EOT\n# not\nEOT\n",
        "RUN cat << \t'EOT' > a\n# not\nEOT\n",
        "RUN cat <<\\\nEOT\n# not\nEOT\n",
        "\\\nRUN cat <<EOT\n# not\nEOT\n",
        "RUN a \\\n\n  && cat <<EOT\n# not\nEOT\n",
        "onbuild copy <<EOT /a\n# not\nEOT\n",
    ] {
        let extraction = extract(source, Language::Dockerfile);
        assert_eq!(extraction.comments, [], "{source}");
        assert!(!extraction.syntax_error, "{source}");
    }
    for source in [
        "RUN echo \"a \\\n <<EOT\"\n# 注記\n",
        "RUN echo it's <<EOT\n# 注記\n",
        "RUN echo '<<' EOT\n# 注記\n",
        "RUN test a < EOT\n# 注記\n",
        "ONBUILD LABEL <<EOT\n# 注記\n",
        "ONBUILD\n# 注記\n",
    ] {
        let extraction = extract(source, Language::Dockerfile);
        assert_eq!(extraction.comments.len(), 1, "{source}");
        assert!(!extraction.syntax_error, "{source}");
    }
    assert!(extract("RUN <<EOT \\\n", Language::Dockerfile).syntax_error);
}

#[test]
fn dockerfile_escape_directive_changes_line_continuation() {
    let continued = |source: &str| found(source, Language::Dockerfile).is_empty();
    assert!(continued("RUN cat \\\n  <<EOT\n# not\nEOT\n"));
    assert!(continued("RUN cat \\  \n  <<EOT\n# not\nEOT\n"));
    assert!(!continued("RUN cat `\nLABEL <<EOT\n# comment\nEOT\n"));
    for directive in [
        "# escape=`",
        "#escape = ` ",
        "  # ESCAPE=`",
        "# syntax=a/b\n# escape=`",
    ] {
        let source = format!("{directive}\nRUN cat `\n  <<EOT\n# not\nEOT\n");
        let texts = found(&source, Language::Dockerfile);
        assert!(texts.iter().all(|comment| comment.3 != "not"), "{source}");
        let source = format!("{directive}\nRUN cat \\\nLABEL <<EOT\n# comment\nEOT\n");
        let texts = found(&source, Language::Dockerfile);
        assert_eq!(texts.last().unwrap().3, "comment", "{source}");
    }
    for directive in [
        "# escape=\\",
        "# escape=``",
        "# escapes=`",
        "# note\n# escape=`",
        "\n# escape=`",
        "FROM a\n# escape=`",
        "# =x\n# escape=`",
        "# a b=x\n# escape=`",
        "# escape `",
    ] {
        let source = format!("{directive}\nRUN cat `\nLABEL <<EOT\n# comment\nEOT\n");
        let texts = found(&source, Language::Dockerfile);
        assert_eq!(texts.last().unwrap().3, "comment", "{source}");
    }
}

#[test]
fn dockerfile_reports_position_and_span() {
    let source = "FROM a\r\n  \t# 注記 \r\n";
    let extraction = extract(source, Language::Dockerfile);
    let comment = &extraction.comments[0];
    assert_eq!((comment.line, comment.end_line, comment.column), (2, 2, 4));
    assert_eq!(comment.code, "  \t");
    assert_eq!(&source[comment.span.clone()], "# 注記 ");
    assert!(!comment.trailing && !comment.after_literal && !comment.jsx_child);
}

#[test]
fn html_comments_after_code_in_scripts() {
    let expected = [trailing(1, "a")];
    assert_eq!(found("x <!-- a\n", Language::JavaScript), expected);
}

#[test]
fn scripts_in_new_or_unusual_syntax_have_no_syntax_error() {
    for source in [
        "export type A = import(\"react\").Ref<string>;\n",
        "export default function (): { a: number };\n",
        "interface A<in out T> { a: T }\n",
        "return 1;\n",
        "await a;\nimport b from \"b\";\n",
    ] {
        assert!(
            !extract(source, Language::TypeScript).syntax_error,
            "{source}"
        );
    }
}

#[test]
fn scripts_with_a_syntax_error_keep_the_comments_before_it() {
    let extraction = extract("// a\nx = = 1; // b\n", Language::JavaScript);
    assert!(extraction.syntax_error);
    assert_eq!(extraction.comments[0].text, "a");
}

#[test]
fn script_comments_know_the_literal_before_them() {
    for (code, expected) in [
        ("a = 'b'", true),
        ("a = 1", true),
        ("a = 1n;", true),
        ("a = `b`;", true),
        ("a = `b${'c'}`;", true),
        ("type A = `b${string}`;", true),
        ("a = b`c`;", false),
        ("a = 1 + b;", false),
        ("a = /1/;", false),
        ("", false),
    ] {
        let extraction = extract(&format!("{code} // c\n"), Language::TypeScript);
        let after_literal: Vec<bool> = extraction
            .comments
            .iter()
            .map(|comment| comment.after_literal)
            .collect();
        assert_eq!(after_literal, [expected], "{code}");
    }
    for source in [
        "a = [\n1, // c\n];\n",
        "a = `${\n'b' // c\n}`;\n",
        "a = b`${\n'b' // c\n}`;\n",
        "a = b(\n'b' // c\n)`d`;\n",
        "type A = `${\n'b' // c\n}`;\n",
    ] {
        let extraction = extract(source, Language::TypeScript);
        assert!(extraction.comments[0].after_literal, "{source}");
    }
}

#[test]
fn only_the_comments_inside_jsx_braces_belong_to_them() {
    let source = "a = <b>{/* c */}</b> as C; /* d */\n";
    let extraction = extract(source, Language::Tsx);
    assert!(!extraction.syntax_error);
    let found: Vec<(&str, bool)> = extraction
        .comments
        .iter()
        .map(|comment| (&source[comment.span.clone()], comment.jsx_child))
        .collect();
    assert_eq!(found, [("{/* c */}", true), ("/* d */", false)]);
}

#[test]
fn reports_position_and_code_before_the_comment() {
    let source = "a = 1\n  値 = \"x\" # 注記\n";
    let extraction = extract(source, Language::Toml);
    let comment = &extraction.comments[0];
    assert_eq!((comment.line, comment.end_line, comment.column), (2, 2, 11));
    assert_eq!(comment.code, "  値 = \"x\" ");
}

#[test]
fn flags_syntax_errors() {
    assert!(extract("a = = 1\n", Language::Toml).syntax_error);
    assert!(extract("a = = 1\n", Language::Python).syntax_error);
    assert!(extract("if\n", Language::Shell).syntax_error);
    let unterminated = extract("RUN <<A <<B\n# a\nA\n# b\n", Language::Dockerfile);
    assert!(unterminated.syntax_error);
    assert_eq!(unterminated.comments, []);
    assert!(extract("RUN <<A\n# a\n", Language::Dockerfile).syntax_error);
    assert!(!extract("RUN <<A <<B\nA\nB\n", Language::Dockerfile).syntax_error);
}
