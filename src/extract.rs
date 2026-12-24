use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;
use tree_sitter::{Node, Parser};

use crate::dockerfile;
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

static SCRIPT_METADATA_START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^# /// [a-zA-Z0-9-]+$").expect("the pattern is valid"));

pub fn extract(source: &str, language: Language) -> Extraction {
    let Some(grammar) = language.grammar() else {
        return dockerfile::extract(source);
    };
    let mut parser = Parser::new();
    parser
        .set_language(&grammar.language)
        .expect("bundled grammar matches the linked tree-sitter ABI");
    let tree = parser
        .parse(source, None)
        .expect("parsing without a timeout or cancellation yields a tree");

    let mut comments = Vec::new();
    let mut pending = vec![tree.root_node()];
    while let Some(node) = pending.pop() {
        if COMMENT_KINDS.contains(&node.kind()) {
            if !is_string_content(node) && !is_shebang(source, node, language) {
                comments.push(comment(
                    source,
                    node,
                    tree.root_node(),
                    language,
                    grammar.literals,
                ));
            }
            continue;
        }
        let first = pending.len();
        pending.extend(node.children(&mut node.walk()));
        pending[first..].reverse();
    }

    if language == Language::Python {
        comments = join_script_metadata(source, comments);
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

fn is_shebang(source: &str, node: Node, language: Language) -> bool {
    matches!(language, Language::Shell | Language::Python)
        && node.start_byte() == 0
        && source.starts_with("#!")
}

fn join_script_metadata(source: &str, comments: Vec<Comment>) -> Vec<Comment> {
    let mut joined = Vec::with_capacity(comments.len());
    let mut rest = comments.as_slice();
    while let Some((first, after)) = rest.split_first() {
        let length = script_metadata_lines(source, rest);
        let Some(last) = length.checked_sub(1).map(|index| &rest[index]) else {
            joined.push(first.clone());
            rest = after;
            continue;
        };
        let text: Vec<&str> = rest[..length]
            .iter()
            .map(|comment| comment.text.as_str())
            .collect();
        joined.push(Comment {
            end_line: last.end_line,
            text: text.join("\n"),
            span: first.span.start..last.span.end,
            ..first.clone()
        });
        rest = &rest[length..];
    }
    joined
}

fn script_metadata_lines(source: &str, comments: &[Comment]) -> usize {
    let raw = |comment: &Comment| source[comment.span.clone()].trim_end();
    if !SCRIPT_METADATA_START.is_match(raw(&comments[0])) {
        return 0;
    }
    comments
        .iter()
        .zip(comments[0].line..)
        .take_while(|(comment, line)| {
            let raw = raw(comment);
            comment.line == *line && comment.column == 1 && (raw == "#" || raw.starts_with("# "))
        })
        .enumerate()
        .filter(|(_, (comment, _))| raw(comment) == "# ///")
        .last()
        .map_or(0, |(index, _)| index + 1)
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

fn comment(source: &str, node: Node, root: Node, language: Language, literals: &[&str]) -> Comment {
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
        after_literal: follows_literal(source, code, line_start, root, language, literals),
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
    literals: &[&str],
) -> bool {
    let value = code.trim_end().trim_end_matches([',', ';']).trim_end();
    let Some(last) = value.chars().next_back() else {
        return false;
    };
    let end = line_start + value.len();
    let mut node = root.descendant_for_byte_range(end - last.len_utf8(), end);
    while let Some(current) = node.filter(|current| current.end_byte() == end) {
        if current.is_named() && literals.contains(&current.kind()) {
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
