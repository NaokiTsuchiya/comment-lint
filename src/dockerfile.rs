use std::collections::VecDeque;

use crate::extract::{Comment, Extraction, Kind};

#[cfg(kani)]
mod proofs;

const HEREDOC_INSTRUCTIONS: [&str; 3] = ["run", "copy", "add"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub enum State {
    Instruction,
    Continued,
    Heredoc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub enum Input {
    Comment,
    Blank,
    Continues,
    Ends { heredocs: bool },
    Body,
    Delimiter { last: bool },
}

impl State {
    pub fn next(self, input: Input) -> Self {
        match (self, input) {
            (Self::Heredoc, Input::Delimiter { last: true }) => Self::Instruction,
            (Self::Heredoc, _) | (_, Input::Ends { heredocs: true }) => Self::Heredoc,
            (_, Input::Continues) => Self::Continued,
            (_, Input::Ends { heredocs: false }) => Self::Instruction,
            _ => self,
        }
    }
}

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
    let mut comments = Vec::new();
    let mut state = State::Instruction;
    let mut instruction = String::new();
    let mut heredocs: VecDeque<Heredoc> = VecDeque::new();
    let mut start = 0;
    for (index, line) in source.split('\n').enumerate() {
        let at = start;
        start += line.len() + 1;
        let line = line.strip_suffix('\r').unwrap_or(line);
        let input = if let Some(heredoc) = heredocs.front().filter(|_| state == State::Heredoc) {
            if heredoc.ends_at(line) {
                heredocs.pop_front();
                Input::Delimiter {
                    last: heredocs.is_empty(),
                }
            } else {
                Input::Body
            }
        } else if line.trim_start().starts_with('#') {
            comments.push(comment(index + 1, at, line));
            Input::Comment
        } else if line.trim().is_empty() {
            Input::Blank
        } else if let Some(rest) = continued(line, escape) {
            instruction.push_str(rest);
            Input::Continues
        } else {
            instruction.push_str(line);
            heredocs = heredocs_of(&std::mem::take(&mut instruction));
            Input::Ends {
                heredocs: !heredocs.is_empty(),
            }
        };
        state = state.next(input);
    }
    Extraction {
        comments,
        syntax_error: state == State::Heredoc || !heredocs_of(&instruction).is_empty(),
    }
}

fn continued(line: &str, escape: char) -> Option<&str> {
    line.trim_end()
        .strip_suffix(escape)
        .filter(|rest| !rest.ends_with(escape))
}

fn heredocs_of(instruction: &str) -> VecDeque<Heredoc> {
    let mut names = instruction.split_whitespace();
    let mut name = names.next().unwrap_or_default();
    if name.eq_ignore_ascii_case("onbuild") {
        name = names.next().unwrap_or_default();
    }
    if !HEREDOC_INSTRUCTIONS
        .iter()
        .any(|instruction| name.eq_ignore_ascii_case(instruction))
    {
        return VecDeque::new();
    }
    words(instruction)
        .iter()
        .filter_map(|word| heredoc(word))
        .collect()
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
            (None, '<') if characters.as_str().starts_with('<') => {
                let rest = &characters.as_str()[1..];
                let name = rest.trim_start_matches([' ', '\t']);
                word.push_str("<<");
                word.push_str(&rest[..rest.len() - name.len()]);
                characters = name.chars();
            }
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
    match quote {
        Some(_) => Vec::new(),
        None => words,
    }
}

fn heredoc(word: &str) -> Option<Heredoc> {
    let rest = word
        .trim_start_matches(|c: char| c.is_ascii_digit())
        .strip_prefix("<<")?;
    let (rest, strips_tabs) = match rest.strip_prefix('-') {
        Some(rest) => (rest, true),
        None => (rest, false),
    };
    let rest = rest.trim_start();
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
