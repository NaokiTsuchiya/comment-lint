use std::collections::{HashMap, HashSet};

use serde::Serialize;

use crate::actions;
use crate::config::{Docblock, ForbiddenPattern, Settings, TrailingNote};
use crate::directive::Directives;
use crate::extract::{Comment, Kind};
use crate::language::{Docs, Language};
use crate::run_state::{End, Input, State};

#[cfg(test)]
mod tests;
use crate::tag;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Violation {
    pub line: usize,
    pub end_line: usize,
    pub column: usize,
    pub rule: &'static str,
    pub message: String,
}

pub struct RuleInfo {
    pub id: &'static str,
    pub summary: &'static str,
    pub detail: &'static str,
}

const BLOCK_COMMENT: &str = "block-comment";
const DOCBLOCK: &str = "docblock";
const FILE_HEADER: &str = "file-header";
const MAX_LINES: &str = "max-lines";
const REQUIRED_PATTERN: &str = "required-pattern";
const FORBIDDEN_PATTERN: &str = "forbidden-pattern";
const TRAILING_NOTE: &str = "trailing-note";

pub const RULES: [RuleInfo; 7] = [
    RuleInfo {
        id: BLOCK_COMMENT,
        summary: "Block comments (/* */) are not allowed.",
        detail: "Reports every /* */ comment, except one in braces of its own among JSX children, which is held to the rules for line comments. Docblocks (/** */) in PHP, JavaScript and TypeScript, and doc comments in Rust, are left to the docblock rule.\n\nOptions: enabled, message.",
    },
    RuleInfo {
        id: DOCBLOCK,
        summary: "Docblocks may hold allowed tags only, not descriptions.",
        detail: "Reports a /** */ comment that has a line of prose or a tag outside the allowed list. Lines that continue an open bracket of a tag (a multi-line array shape), and lines indented further than the tag, belong to that tag, and a line that is a tool directive is left out. In Rust, reports every doc comment (///, //!, /** */ and /*! */): they have no tags.\n\nOptions: enabled, message, tags (names without the @; a trailing * matches any suffix; replaces the default list), no-description (tags that may hold a type and a name only: param, param-out, return, returns, var, throws, type, prop, property, property-read, property-write, or one of them after phpstan-, psalm- or phan-, except type).",
    },
    RuleInfo {
        id: FILE_HEADER,
        summary: "A comment at the top of a file, detached from code, is not allowed.",
        detail: "Reports line comments that come before the first code and are followed by a blank line or the end of the file. A comment directly above the first code is not a header.\n\nOptions: enabled, message.",
    },
    RuleInfo {
        id: MAX_LINES,
        summary: "Consecutive line comments are limited to a number of lines.",
        detail: "Reports a run of standalone line comments longer than max. The comment lines right above a tool directive are counted the same way.\n\nOptions: enabled, message, max (default 2).",
    },
    RuleInfo {
        id: REQUIRED_PATTERN,
        summary: "A standalone comment must match a pattern.",
        detail: "Reports a run of standalone line comments in which no line matches pattern. The comment lines right above a tool directive are exempt. Off until pattern is set.\n\nOptions: enabled, message, pattern (regex).",
    },
    RuleInfo {
        id: FORBIDDEN_PATTERN,
        summary: "A comment must not match any of the patterns.",
        detail: "Reports every comment, tool directives included, that matches one of patterns, with the message of the first pattern that matches. A match that lies inside a match of except is ignored. Off until patterns is set.\n\nOptions: enabled, message, patterns (list of regexes, or of tables with pattern and, for that pattern alone, message and except), except (regex list).",
    },
    RuleInfo {
        id: TRAILING_NOTE,
        summary: "A trailing comment must be a short note right after a literal value.",
        detail: "Reports a line comment that follows code unless the code ends with a string, number or date literal (a trailing , or ; is fine) and the note is at most max-length characters and matches none of forbidden. A line whose code matches allow.code is exempt; with allow.text the note must match it. In YAML, the version next to a GitHub Action pinned to a commit SHA is exempt, and a permission of a workflow, such as contents: read, counts as a literal.\n\nOptions: enabled, message, max-length (default 60), forbidden (regex list), allow (list of code, text, message).",
    },
];

pub fn check(
    source: &str,
    language: Language,
    comments: &[Comment],
    settings: &Settings,
) -> Vec<Violation> {
    let mut violations = Vec::new();
    for comment in comments {
        inspect(source, comment, language, settings, &mut violations);
    }
    inspect_runs(source, language, comments, settings, &mut violations);
    violations.sort_by_key(|violation| (violation.line, violation.column));
    violations
}

fn violation(comment: &Comment, rule: &'static str, message: String) -> Violation {
    Violation {
        line: comment.line,
        end_line: comment.end_line,
        column: comment.column,
        rule,
        message,
    }
}

fn message(custom: &Option<String>, default: impl FnOnce() -> String) -> String {
    custom.clone().unwrap_or_else(default)
}

fn inspect(
    source: &str,
    comment: &Comment,
    language: Language,
    settings: &Settings,
    violations: &mut Vec<Violation>,
) {
    if let Some(found) = settings
        .forbidden_pattern
        .as_ref()
        .and_then(|rule| forbidden(comment, rule))
    {
        violations.push(violation(comment, FORBIDDEN_PATTERN, found));
    }
    let has_tags = comment.kind == Kind::Doc
        && language.docs() == Docs::Tagged
        && comment.text.starts_with('@');
    if !has_tags && settings.directives.is_match(&comment.text) {
        return;
    }
    let found = match comment.kind {
        Kind::Block if !comment.jsx_child => settings.block_comment.as_ref().map(|rule| {
            (
                BLOCK_COMMENT,
                message(&rule.message, || {
                    "block comments are not allowed".to_string()
                }),
            )
        }),
        Kind::Doc => settings
            .docblock
            .as_ref()
            .and_then(|rule| match language.docs() {
                Docs::Rust => Some(message(&rule.message, || {
                    "doc comments are not allowed".to_string()
                })),
                Docs::Tagged | Docs::None => docblock(
                    &source[comment.span.clone()],
                    language,
                    &settings.directives,
                    rule,
                ),
            })
            .map(|found| (DOCBLOCK, found)),
        Kind::Line | Kind::Block if comment.trailing => settings
            .trailing_note
            .as_ref()
            .and_then(|rule| trailing(comment, language, &settings.directives, rule))
            .map(|found| (TRAILING_NOTE, found)),
        Kind::Line | Kind::Block => None,
    };
    if let Some((rule, found)) = found {
        violations.push(violation(comment, rule, found));
    }
}

fn forbidden(comment: &Comment, rule: &ForbiddenPattern) -> Option<String> {
    let entry = rule.patterns.iter().find(|entry| {
        let excepted: Vec<(usize, usize)> = entry
            .except
            .iter()
            .flat_map(|pattern| pattern.find_iter(&comment.text))
            .map(|found| (found.start(), found.end()))
            .collect();
        entry.pattern.find_iter(&comment.text).any(|found| {
            !excepted
                .iter()
                .any(|&(start, end)| start <= found.start() && found.end() <= end)
        })
    })?;
    Some(message(&entry.message, || {
        format!("comment matches the forbidden pattern `{}`", entry.pattern)
    }))
}

fn docblock(
    raw: &str,
    language: Language,
    directives: &Directives,
    rule: &Docblock,
) -> Option<String> {
    for entry in tag::entries(raw) {
        if directives.is_match(&entry) {
            continue;
        }
        let Some(tag) = tag::name(&entry) else {
            return Some(message(&rule.message, || {
                "docblocks may hold tags only, not descriptions".to_string()
            }));
        };
        if !rule.allows(tag) {
            return Some(message(&rule.message, || {
                format!("docblock tag @{tag} is not in the allowed tags")
            }));
        }
        let content = entry.trim_start_matches(['{', '@']);
        if rule.forbids_description(tag)
            && tag::has_description(tag, &content[tag.len()..], language)
        {
            return Some(message(&rule.message, || {
                format!("docblock tag @{tag} may hold a type and a name only, not a description")
            }));
        }
    }
    None
}

fn trailing(
    comment: &Comment,
    language: Language,
    directives: &Directives,
    rule: &TrailingNote,
) -> Option<String> {
    if rule
        .allow
        .iter()
        .any(|allow| allow.permits(&comment.code, &comment.text))
    {
        return None;
    }
    if let Some(allow) = rule
        .allow
        .iter()
        .find(|allow| allow.code.is_match(&comment.code))
    {
        let default = || "the comment on this line does not match the allowed form".to_string();
        return Some(
            allow
                .message
                .clone()
                .or_else(|| rule.message.clone())
                .unwrap_or_else(default),
        );
    }
    let is_yaml = language == Language::Yaml;
    if is_yaml && actions::is_version_of_pin(&comment.code, &comment.text, directives) {
        return None;
    }
    if !(comment.after_literal || is_yaml && actions::is_permission(&comment.code)) {
        return Some(message(&rule.message, || {
            "a trailing comment is allowed only right after a string, number or date literal"
                .to_string()
        }));
    }
    let too_long = comment.text.chars().count() > rule.max_length;
    if too_long
        || rule
            .forbidden
            .iter()
            .any(|pattern| pattern.is_match(&comment.text))
    {
        return Some(message(&rule.message, || {
            format!(
                "keep a note on a value to a few words ({} characters at most)",
                rule.max_length
            )
        }));
    }
    None
}

pub fn list(
    source: &str,
    language: Language,
    comments: &[Comment],
    settings: &Settings,
    all: bool,
) -> Vec<Comment> {
    let runs = runs(source, language, comments, settings);
    let joined: HashSet<(usize, usize)> = runs
        .iter()
        .flat_map(|run| &run.comments)
        .map(|comment| (comment.line, comment.column))
        .collect();
    let mut listed: Vec<Comment> = comments
        .iter()
        .filter(|comment| !joined.contains(&(comment.line, comment.column)))
        .filter(|comment| all || !is_tool_comment(source, comment, language, settings))
        .cloned()
        .chain(runs.iter().map(Run::joined))
        .collect();
    listed.sort_by_key(|comment| (comment.line, comment.column));
    listed
}

fn is_tool_comment(
    source: &str,
    comment: &Comment,
    language: Language,
    settings: &Settings,
) -> bool {
    let is_directive = settings.directives.is_match(&comment.text);
    if comment.kind == Kind::Doc && language.docs() == Docs::Tagged {
        let is_whole = is_directive && !comment.text.starts_with('@');
        return is_whole
            || is_unreported_docblock_of_types(&source[comment.span.clone()], language, settings);
    }
    let allowed_note = comment.is_line_like()
        && comment.trailing
        && settings.trailing_note.as_ref().is_some_and(|rule| {
            rule.allow
                .iter()
                .any(|allow| allow.permits(&comment.code, &comment.text))
        });
    let is_unreported_version = language == Language::Yaml
        && actions::is_version_of_pin(&comment.code, &comment.text, &settings.directives)
        && settings
            .trailing_note
            .as_ref()
            .is_none_or(|rule| trailing(comment, language, &settings.directives, rule).is_none());
    allowed_note || is_directive || is_unreported_version
}

fn is_unreported_docblock_of_types(raw: &str, language: Language, settings: &Settings) -> bool {
    let passes_check = |entry: &str| {
        settings
            .docblock
            .as_ref()
            .is_none_or(|rule| tag::name(entry).is_some_and(|tag| rule.allows(tag)))
    };
    let entries = tag::entries(raw);
    !entries.is_empty()
        && entries.iter().all(|entry| {
            settings.directives.is_match(entry)
                || tag::holds_only_types_and_names(entry, language) && passes_check(entry)
        })
}

pub struct Run<'a> {
    pub comments: Vec<&'a Comment>,
    end: End,
}

impl Run<'_> {
    pub fn joined(&self) -> Comment {
        Comment::join(&self.comments)
    }
}

pub fn runs<'a>(
    source: &str,
    language: Language,
    comments: &'a [Comment],
    settings: &Settings,
) -> Vec<Run<'a>> {
    let mut standalone: HashMap<usize, &Comment> = HashMap::new();
    for comment in comments.iter().filter(|comment| !comment.trailing) {
        standalone.entry(comment.line).or_insert(comment);
    }

    let lines: Vec<&str> = source.lines().collect();
    let code = without_comments(source, comments);
    let code: Vec<&str> = code.split('\n').collect();
    let mut runs: Vec<Run> = Vec::new();
    let mut open: Vec<&Comment> = Vec::new();
    let mut state = State::BeforeCode;
    let mut read = |input: Input, comment: Option<&'a Comment>| {
        let end;
        (state, end) = state.next(input);
        if let Some(end) = end {
            let comments = std::mem::take(&mut open);
            runs.push(Run { comments, end });
        }
        open.extend(comment);
    };
    let mut resume = 0;
    for (index, line) in lines.iter().enumerate() {
        if index < resume {
            continue;
        }
        if let Some(&comment) = standalone.get(&(index + 1)) {
            if settings.directives.is_match(&comment.text) {
                read(Input::Directive, None);
            } else if comment.is_line_like() {
                read(Input::LineComment, Some(comment));
            } else {
                read(Input::OtherComment, None);
            }
            resume = comment.end_line;
            if !code[comment.end_line - 1].trim().is_empty() {
                read(Input::Code, None);
            }
        } else if line.trim().is_empty() {
            read(Input::Blank, None);
        } else if language.may_precede_file_header(index, line) {
            read(Input::Opening, None);
        } else {
            read(Input::Code, None);
        }
    }
    read(Input::Blank, None);
    runs
}

fn inspect_runs(
    source: &str,
    language: Language,
    comments: &[Comment],
    settings: &Settings,
    violations: &mut Vec<Violation>,
) {
    for run in runs(source, language, comments, settings) {
        if let Some((rule, message)) = group_violation(&run.comments, run.end, settings) {
            violations.push(violation(&run.joined(), rule, message));
        }
    }
}

fn without_comments(source: &str, comments: &[Comment]) -> String {
    let mut code = String::with_capacity(source.len());
    let mut end = 0;
    for span in comments.iter().map(|comment| &comment.span) {
        let start = span.start.max(end);
        code.push_str(&source[end..start]);
        end = span.end.max(start);
        code.extend(source[start..end].chars().filter(|c| *c == '\n'));
    }
    code.push_str(&source[end..]);
    code
}

fn group_violation(
    group: &[&Comment],
    end: End,
    settings: &Settings,
) -> Option<(&'static str, String)> {
    if let (End::Header, Some(rule)) = (end, &settings.file_header) {
        let default =
            || "a comment at the top of a file, detached from code, is not allowed".to_string();
        return Some((FILE_HEADER, message(&rule.message, default)));
    }
    let count: usize = group
        .iter()
        .map(|comment| comment.text.lines().count().max(1))
        .sum();
    if let Some(rule) = settings.max_lines.as_ref().filter(|rule| count > rule.max) {
        let default = || format!("comments are limited to {} lines", rule.max);
        return Some((MAX_LINES, message(&rule.message, default)));
    }
    let rule = settings
        .required_pattern
        .as_ref()
        .filter(|_| end != End::Reason)?;
    if group
        .iter()
        .any(|comment| rule.pattern.is_match(&comment.text))
    {
        return None;
    }
    let default = || {
        format!(
            "comment does not match the required pattern `{}`",
            rule.pattern
        )
    };
    Some((REQUIRED_PATTERN, message(&rule.message, default)))
}
