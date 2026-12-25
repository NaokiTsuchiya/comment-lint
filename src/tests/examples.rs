use std::collections::HashSet;
use std::fmt::Write;
use std::path::PathBuf;

use crate::config::Config;
use crate::extract::extract;
use crate::language::Language;
use crate::rules::{RULES, check};

const DOCUMENT: &str = include_str!("../../tests/examples.md");
const OK: &str = "✅";
const NG: &str = "❌";

struct Block {
    path: PathBuf,
    text: String,
}

struct Example {
    section: String,
    mark: String,
    title: String,
    blocks: Vec<Block>,
    results: Vec<String>,
}

impl Example {
    fn code(&self) -> (&Block, Language) {
        let block = self.blocks.last().expect(&self.title);
        let language = Language::from_path(&block.path).expect(&self.title);
        (block, language)
    }

    fn config(&self) -> &str {
        match self.blocks.as_slice() {
            [config, _] => &config.text,
            [_] => "",
            _ => panic!("{}: one block of code, or a config and code", self.title),
        }
    }
}

fn examples() -> Vec<Example> {
    let mut examples: Vec<Example> = Vec::new();
    let mut section = "";
    let mut lines = DOCUMENT.lines();
    while let Some(line) = lines.next() {
        if let Some(name) = line.strip_prefix("## ") {
            section = name;
        } else if let Some(heading) = line.strip_prefix("### ") {
            let (mark, title) = heading.split_once(' ').expect(heading);
            examples.push(Example {
                section: section.to_string(),
                mark: mark.to_string(),
                title: title.to_string(),
                blocks: Vec::new(),
                results: Vec::new(),
            });
        } else if let Some(extension) = line.strip_prefix("```") {
            let code: Vec<&str> = lines.by_ref().take_while(|line| *line != "```").collect();
            examples.last_mut().expect(line).blocks.push(Block {
                path: PathBuf::from(format!("example.{extension}")),
                text: code.join("\n") + "\n",
            });
        } else if line.starts_with("- Line ") {
            let example = examples.last_mut().expect(line);
            example.results.push(line.to_string());
        }
    }
    examples
}

fn anchor(heading: &str) -> String {
    heading
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

#[test]
fn examples_report_what_the_document_says() {
    for example in examples() {
        let title = &example.title;
        let (code, language) = example.code();
        let settings = Config::parse(example.config()).unwrap().compile().unwrap();
        let extraction = extract(&code.text, language);
        assert!(!extraction.syntax_error, "{title}");
        let settings = settings.for_path(&code.path);
        let results: Vec<String> = check(&code.text, language, &extraction.comments, &settings)
            .into_iter()
            .map(|found| {
                format!(
                    "- Line {}: {} (`{}`)",
                    found.line, found.message, found.rule
                )
            })
            .collect();
        assert_eq!(results, example.results, "{title}");
        let mark = if results.is_empty() { OK } else { NG };
        assert_eq!(example.mark, mark, "{title}");
    }
}

#[test]
fn contents_list_every_example() {
    let mut contents = String::new();
    let mut section = String::new();
    let mut anchors = HashSet::new();
    for example in examples() {
        if section != example.section {
            section.clone_from(&example.section);
            write!(contents, "\n**{section}**\n\n").unwrap();
        }
        let (mark, title) = (&example.mark, &example.title);
        let anchor = anchor(&format!("{mark} {title}"));
        writeln!(contents, "- {mark} [{title}](#{anchor})").unwrap();
        assert!(anchors.insert(anchor), "two examples are named {title}");
    }
    assert!(
        DOCUMENT.contains(&format!("{contents}\n## ")),
        "the contents of tests/examples.md must be:\n{contents}"
    );
}

#[test]
fn every_language_and_rule_has_examples() {
    let examples = examples();
    for language in Language::ALL {
        for mark in [OK, NG] {
            assert!(
                examples
                    .iter()
                    .any(|example| example.mark == mark && example.code().1 == language),
                "add a {mark} example in {language:?} to tests/examples.md, and one of each for its doc comments if it has them"
            );
        }
    }
    for rule in RULES {
        let reported = format!("(`{}`)", rule.id);
        assert!(
            examples
                .iter()
                .flat_map(|example| &example.results)
                .any(|result| result.ends_with(&reported)),
            "add an example that {} reports to tests/examples.md",
            rule.id
        );
    }
}
