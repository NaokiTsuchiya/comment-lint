use crate::extract::{Comment, Extraction, Kind};

const HEREDOC_INSTRUCTIONS: [&str; 4] = ["run", "copy", "add", "onbuild"];

struct Heredoc {
    delimiter: String,
    strips_tabs: bool,
}

impl Heredoc {
    fn ends_at(&self, line: &str) -> bool {
        let line = match self.strips_tabs {
            true => line.trim_start_matches('\t'),
            false => line,
        };
        line == self.delimiter
    }
}

pub fn extract(source: &str) -> Extraction {
    let escape = escape_character(source);
    let mut start = 0;
    let mut lines = source.split('\n').enumerate().map(|(index, line)| {
        let at = start;
        start += line.len() + 1;
        (index + 1, at, line.strip_suffix('\r').unwrap_or(line))
    });

    let mut comments = Vec::new();
    let mut syntax_error = false;
    let mut takes_heredocs = false;
    let mut continued = false;
    let mut pending: Vec<Heredoc> = Vec::new();
    while let Some((number, start, line)) = lines.next() {
        let code = line.trim();
        if code.starts_with('#') {
            comments.push(comment(number, start, line));
            continue;
        }
        if code.is_empty() {
            continue;
        }
        if !continued {
            let instruction = code.split_whitespace().next().unwrap_or_default();
            takes_heredocs = HEREDOC_INSTRUCTIONS
                .iter()
                .any(|name| instruction.eq_ignore_ascii_case(name));
        }
        if takes_heredocs {
            pending.extend(words(code).iter().filter_map(|word| heredoc(word)));
        }
        continued = code
            .strip_suffix(escape)
            .is_some_and(|rest| !rest.ends_with(escape));
        if continued {
            continue;
        }
        for heredoc in pending.drain(..) {
            let ended = lines.by_ref().any(|(_, _, body)| heredoc.ends_at(body));
            syntax_error |= !ended;
        }
    }
    Extraction {
        comments,
        syntax_error,
    }
}

fn comment(number: usize, start: usize, line: &str) -> Comment {
    let body = line.trim_start();
    let code = &line[..line.len() - body.len()];
    Comment {
        line: number,
        end_line: number,
        column: code.chars().count() + 1,
        kind: Kind::Line,
        trailing: false,
        code: code.to_string(),
        text: body[1..].trim().to_string(),
        after_literal: false,
        jsx_child: false,
        span: start + code.len()..start + line.len(),
    }
}

fn escape_character(source: &str) -> char {
    for line in source.lines() {
        let Some((name, value)) = line
            .trim_start()
            .strip_prefix('#')
            .and_then(|directive| directive.split_once('='))
        else {
            break;
        };
        let name = name.trim();
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric()) {
            break;
        }
        if name.eq_ignore_ascii_case("escape") && value.trim() == "`" {
            return '`';
        }
    }
    '\\'
}

fn words(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quote = None;
    let mut characters = line.chars();
    while let Some(character) = characters.next() {
        match (quote, character) {
            (None, ' ' | '\t') => words.push(std::mem::take(&mut word)),
            (None | Some('"'), '\\') => {
                word.push(character);
                word.extend(characters.next());
            }
            (None, '\'' | '"') => {
                quote = Some(character);
                word.push(character);
            }
            (Some(open), _) if open == character => {
                quote = None;
                word.push(character);
            }
            _ => word.push(character),
        }
    }
    words.push(word);
    words
}

fn heredoc(word: &str) -> Option<Heredoc> {
    let rest = word
        .trim_start_matches(|c: char| c.is_ascii_digit())
        .strip_prefix("<<")?;
    let (rest, strips_tabs) = match rest.strip_prefix('-') {
        Some(rest) => (rest, true),
        None => (rest, false),
    };
    if rest.contains('<') {
        return None;
    }
    let mut delimiter = String::new();
    let mut characters = rest.chars();
    while let Some(character) = characters.next() {
        match character {
            '\'' | '"' => {}
            '\\' => delimiter.extend(characters.next()),
            _ => delimiter.push(character),
        }
    }
    (!delimiter.is_empty()).then_some(Heredoc {
        delimiter,
        strips_tabs,
    })
}
