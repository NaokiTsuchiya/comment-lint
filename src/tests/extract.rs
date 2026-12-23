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
}
