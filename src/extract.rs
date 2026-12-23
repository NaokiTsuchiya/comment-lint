use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;
use tree_sitter::{Node, Parser};

use crate::language::Language;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Line,
    Block,
    Doc,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Comment {
    pub line: usize,
    pub end_line: usize,
    pub column: usize,
    pub kind: Kind,
    pub trailing: bool,
    pub code: String,
    pub text: String,
    #[serde(skip)]
    pub after_literal: bool,
    #[serde(skip)]
    pub jsx_child: bool,
    #[serde(skip)]
    pub span: Range<usize>,
}

impl Comment {
    pub fn is_line_like(&self) -> bool {
        self.kind == Kind::Line || self.jsx_child
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Extraction {
    pub comments: Vec<Comment>,
    pub syntax_error: bool,
}

const COMMENT_KINDS: [&str; 2] = ["comment", "html_comment"];
const STRING_KINDS: [&str; 2] = ["heredoc", "nowdoc"];

static YAML_DATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}([Tt ][0-9]{2}:[0-9]{2}:[0-9]{2}(\.[0-9]+)? ?(Z|[+-][0-9]{2}(:?[0-9]{2})?)?)?$")
        .expect("the pattern is valid")
});

pub fn extract(source: &str, language: Language) -> Extraction {
    let mut parser = Parser::new();
    parser
        .set_language(&language.grammar())
        .expect("bundled grammar matches the linked tree-sitter ABI");
    let tree = parser
        .parse(source, None)
        .expect("parsing without a timeout or cancellation yields a tree");

    let mut comments = Vec::new();
    let mut pending = vec![tree.root_node()];
    while let Some(node) = pending.pop() {
        if COMMENT_KINDS.contains(&node.kind()) {
            if !is_string_content(node) {
                comments.push(comment(source, node, tree.root_node(), language));
            }
            continue;
        }
        let first = pending.len();
        pending.extend(node.children(&mut node.walk()));
        pending[first..].reverse();
    }

    Extraction {
        comments,
        syntax_error: tree.root_node().has_error(),
    }
}

fn is_string_content(node: Node) -> bool {
    node.parent()
        .is_some_and(|parent| STRING_KINDS.contains(&parent.kind()))
}

fn jsx_braces(node: Node) -> Option<Node> {
    let braces = node
        .parent()
        .filter(|parent| parent.kind() == "jsx_expression")?;
    let is_child = braces.parent()?.kind() == "jsx_element";
    let only_comments = braces
        .named_children(&mut braces.walk())
        .all(|child| COMMENT_KINDS.contains(&child.kind()));
    (is_child && only_comments).then_some(braces)
}

fn comment(source: &str, node: Node, root: Node, language: Language) -> Comment {
    let raw = source[node.byte_range()].trim_end();
    let start = node.start_position();
    let line_start = node.start_byte() - start.column;
    let code = &source[line_start..node.start_byte()];
    let (kind, text) = classify(raw, language);
    let braces = jsx_braces(node).filter(|_| kind == Kind::Block);
    let before = code.trim();
    Comment {
        line: start.row + 1,
        end_line: start.row + 1 + raw.matches('\n').count(),
        column: code.chars().count() + 1,
        kind,
        trailing: !(before.is_empty() || braces.is_some() && before == "{"),
        code: code.to_string(),
        text,
        after_literal: follows_literal(source, code, line_start, root, language),
        jsx_child: braces.is_some(),
        span: braces.unwrap_or(node).byte_range(),
    }
}

fn follows_literal(
    source: &str,
    code: &str,
    line_start: usize,
    root: Node,
    language: Language,
) -> bool {
    let value = code.trim_end().trim_end_matches([',', ';']).trim_end();
    let Some(last) = value.chars().next_back() else {
        return false;
    };
    let end = line_start + value.len();
    let mut node = root.descendant_for_byte_range(end - last.len_utf8(), end);
    while let Some(current) = node.filter(|current| current.end_byte() == end) {
        if current.is_named() && literal_kinds(language).contains(&current.kind()) {
            return !is_tagged(current);
        }
        if language == Language::Yaml && YAML_DATE.is_match(&source[current.byte_range()]) {
            return true;
        }
        node = current.parent();
    }
    false
}

fn is_tagged(literal: Node) -> bool {
    literal.kind() == "template_string"
        && literal
            .parent()
            .is_some_and(|parent| parent.kind() == "call_expression")
}

fn literal_kinds(language: Language) -> &'static [&'static str] {
    match language {
        Language::Php => &["string", "encapsed_string", "integer", "float"],
        Language::TypeScript | Language::Tsx | Language::JavaScript => &[
            "string",
            "template_string",
            "template_literal_type",
            "number",
        ],
        Language::Yaml => &[
            "double_quote_scalar",
            "single_quote_scalar",
            "integer_scalar",
            "float_scalar",
        ],
        Language::Hcl => &["numeric_lit", "string_lit", "quoted_template"],
        Language::Toml => &[
            "string",
            "integer",
            "float",
            "local_date",
            "local_date_time",
            "local_time",
            "offset_date_time",
        ],
    }
}

fn has_docblocks(language: Language) -> bool {
    matches!(
        language,
        Language::Php | Language::TypeScript | Language::Tsx | Language::JavaScript
    )
}

fn classify(raw: &str, language: Language) -> (Kind, String) {
    if let Some(body) = raw.strip_prefix("/*") {
        let body = body.strip_suffix("*/").unwrap_or(body);
        let kind = if body.starts_with('*') && has_docblocks(language) {
            Kind::Doc
        } else {
            Kind::Block
        };
        let lines: Vec<&str> = body
            .lines()
            .map(|line| {
                let line = line.trim();
                line.strip_prefix('*').map_or(line, str::trim_start)
            })
            .collect();
        return (kind, lines.join("\n").trim().to_string());
    }
    let body = if let Some(body) = raw.strip_prefix("<!--") {
        body.strip_suffix("-->").unwrap_or(body)
    } else {
        raw.strip_prefix("//")
            .or_else(|| raw.strip_prefix('#'))
            .unwrap_or(raw)
    };
    (Kind::Line, body.trim().to_string())
}
