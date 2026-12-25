use crate::config::Config;
use crate::extract::extract;
use crate::language::Language;
use crate::rules::{check, runs};
use regex::Regex;

const LINES: [(char, &str); 7] = [
    ('.', ""),
    ('c', "// note"),
    ('d', "// @ts-ignore"),
    ('b', "/* note */"),
    ('x', "x;"),
    ('t', "x; // note"),
    ('m', "/* note */ x;"),
];
const LENGTH: usize = 5;

fn shapes() -> Vec<String> {
    let mut shapes = vec![String::new()];
    let mut from = 0;
    for _ in 0..LENGTH {
        let to = shapes.len();
        for index in from..to {
            for (letter, _) in LINES {
                shapes.push(format!("{}{letter}", shapes[index]));
            }
        }
        from = to;
    }
    shapes
}

#[test]
fn runs_follow_from_the_shape_of_every_short_file() {
    let config = "[rules.max-lines]\nenabled = false\n[rules.required-pattern]\npattern = 'must'\n";
    let settings = Config::parse(config).unwrap().compile().unwrap();
    let run = Regex::new("c+").unwrap();
    let language = Language::TypeScript;
    for shape in shapes() {
        for opening in ["", "#!/usr/bin/env node\n"] {
            let mut source = opening.to_string();
            for letter in shape.chars() {
                let (_, line) = LINES.iter().find(|(name, _)| *name == letter).unwrap();
                source.push_str(line);
                source.push('\n');
            }
            let offset = opening.lines().count();
            let mut expected_runs = Vec::new();
            let mut expected_rules = Vec::new();
            for found in run.find_iter(&shape) {
                let (first, last) = (found.start() + 1 + offset, found.end() + offset);
                expected_runs.push((first, last));
                let has_code_before = shape[..found.start()].contains(['x', 't', 'm']);
                match shape[found.end()..].chars().next() {
                    Some('d') => {}
                    None | Some('.') if !has_code_before => {
                        expected_rules.push((first, "file-header"));
                    }
                    _ => expected_rules.push((first, "required-pattern")),
                }
            }
            let comments = extract(&source, language).comments;
            let found_runs: Vec<(usize, usize)> = runs(&source, language, &comments, &settings)
                .iter()
                .map(|run| (run.joined().line, run.joined().end_line))
                .collect();
            let found_rules: Vec<(usize, &str)> = check(&source, language, &comments, &settings)
                .iter()
                .map(|violation| (violation.line, violation.rule))
                .filter(|(_, rule)| ["file-header", "required-pattern"].contains(rule))
                .collect();
            assert_eq!(found_runs, expected_runs, "{source}");
            assert_eq!(found_rules, expected_rules, "{source}");
        }
    }
}
