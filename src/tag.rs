use crate::language::Language;

const NAMED: [&str; 6] = [
    "param",
    "param-out",
    "property",
    "property-read",
    "property-write",
    "prop",
];
const UNNAMED: [&str; 4] = ["return", "returns", "var", "throws"];
// tags that hold a type too, but that `no-description` does not take
const TYPES_IN_PHP: [&str; 10] = [
    "assert",
    "assert-if-true",
    "assert-if-false",
    "extends",
    "template-extends",
    "implements",
    "template-implements",
    "use",
    "template-use",
    "mixin",
];
const TEMPLATES: [&str; 3] = ["template", "template-covariant", "template-contravariant"];
const VENDORS: [&str; 3] = ["phpstan-", "psalm-", "phan-"];

struct Line<'a> {
    indent: usize,
    text: &'a str,
}

pub fn entries(raw: &str) -> Vec<String> {
    let body = raw.split_once("/*").map_or(raw, |(_, body)| body);
    let body = body.rsplit_once("*/").map_or(body, |(body, _)| body);
    let lines: Vec<Line> = body
        .lines()
        .map(|line| {
            let line = line.trim_start().strip_prefix('*').unwrap_or(line);
            let text = line.trim_start();
            Line {
                indent: line.len() - text.len(),
                text: text.trim_end(),
            }
        })
        .collect();

    let mut entries: Vec<String> = Vec::new();
    let mut indent = None;
    let mut closes = 0;
    for (index, line) in lines.iter().enumerate() {
        let inside = index < closes;
        if !inside {
            closes = index + bracketed(&lines[index..]);
        }
        let goes_on = indent.is_some_and(|indent| line.indent > indent) && !is_start(line.text);
        match entries.last_mut() {
            Some(entry) if inside || goes_on => {
                entry.push('\n');
                entry.push_str(line.text);
            }
            _ if line.text.is_empty() => indent = None,
            _ => {
                entries.push(line.text.to_string());
                indent = Some(line.indent);
            }
        }
    }
    entries
}

fn is_start(text: &str) -> bool {
    text.is_empty() || text.starts_with('@')
}

// a bracket that never closes is prose, as in `a < b`: it must not take the next lines
fn bracketed(lines: &[Line]) -> usize {
    let mut depth = 0;
    for (index, line) in lines.iter().enumerate() {
        if index > 0 && line.text.starts_with('@') {
            break;
        }
        depth = (depth + bracket_balance(line.text)).max(0);
        if depth == 0 {
            return index + 1;
        }
    }
    1
}

pub fn name(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("{@").or_else(|| line.strip_prefix('@'))?;
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .unwrap_or(rest.len());
    (end > 0).then(|| &rest[..end])
}

pub fn is_typed(tag: &str) -> bool {
    let base = base(tag);
    // @psalm-type names a type, unlike the @type of JSDoc
    tag == "type" || NAMED.contains(&base) || UNNAMED.contains(&base)
}

fn base(tag: &str) -> &str {
    VENDORS
        .iter()
        .find_map(|vendor| tag.strip_prefix(vendor))
        .unwrap_or(tag)
}

pub fn has_description(tag: &str, content: &str, language: Language) -> bool {
    let parts = parts(content);
    let mut parts = parts.iter().peekable();
    if language == Language::Php {
        parts.next_if(|part| !is_variable(part));
        parts.next_if(|part| is_variable(part));
    } else {
        parts.next_if(|part| part.starts_with('{'));
        parts.next_if(|_| NAMED.contains(&base(tag)));
    }
    parts.next().is_some()
}

// whether nothing but types and names follows the tag
pub fn is_bare(entry: &str, language: Language) -> bool {
    let Some(tag) = name(entry) else {
        return false;
    };
    let content = entry.trim_start_matches(['{', '@'])[tag.len()..].trim();
    if matches!(content, "" | "}") {
        return true;
    }
    if is_typed(tag) {
        return !has_description(tag, content, language);
    }
    if language != Language::Php {
        return false;
    }
    let base = base(tag);
    if TEMPLATES.contains(&base) {
        let parts = parts(content);
        return parts.len() == 1 || parts.len() == 3 && parts[1] == "of";
    }
    TYPES_IN_PHP.contains(&base) && !has_description(tag, content, language)
}

fn is_variable(part: &str) -> bool {
    part.trim_start_matches(['&', '.']).starts_with('$')
}

fn parts(content: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    let mut depth = 0;
    let mut continues = false;
    for word in content.split_whitespace() {
        let joins = word.starts_with('|') || word.starts_with('&') && !is_variable(word);
        match parts.last_mut() {
            Some(last) if depth > 0 || continues || joins => {
                last.push(' ');
                last.push_str(word);
            }
            _ => parts.push(word.to_string()),
        }
        depth = (depth + bracket_balance(word)).max(0);
        continues = word.ends_with(['|', '&']) || word.ends_with("):");
    }
    parts
}

pub fn bracket_balance(line: &str) -> i32 {
    let mut balance = 0;
    let mut previous = ' ';
    for c in line.chars() {
        match c {
            '{' | '[' | '(' | '<' => balance += 1,
            '}' | ']' | ')' => balance -= 1,
            '>' if previous != '=' && previous != '-' => balance -= 1,
            _ => {}
        }
        previous = c;
    }
    balance
}
