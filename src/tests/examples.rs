use std::collections::HashSet;
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::{env, fs};

use crate::config::Config;
use crate::extract::extract;
use crate::language::Language;
use crate::rules::{RULES, check};

const DOCUMENT: &str = include_str!("../../tests/examples.md");
const CONTENTS: &str = "<!-- INSTA_UPDATE=always cargo test examples writes this list, the marks and the `- Line` lines -->\n";
const RESULT: &str = "- Line ";
const OK: &str = "✅";
const NG: &str = "❌";

struct Block {
    path: PathBuf,
    text: String,
}

struct Example {
    section: String,
    heading: String,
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

    fn mark(&self) -> &'static str {
        if self.results.is_empty() { OK } else { NG }
    }

    fn check(&self) -> Vec<String> {
        let (code, language) = self.code();
        let settings = Config::parse(self.config()).unwrap().compile().unwrap();
        let extraction = extract(&code.text, language);
        assert!(!extraction.syntax_error, "{}", self.title);
        let settings = settings.for_path(&code.path);
        check(&code.text, language, &extraction.comments, &settings)
            .into_iter()
            .map(|found| {
                format!(
                    "{RESULT}{}: {} (`{}`)",
                    found.line, found.message, found.rule
                )
            })
            .collect()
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
            examples.push(Example {
                section: section.to_string(),
                heading: heading.to_string(),
                title: heading
                    .trim_start_matches(OK)
                    .trim_start_matches(NG)
                    .trim_start()
                    .to_string(),
                blocks: Vec::new(),
                results: Vec::new(),
            });
        } else if let Some(extension) = line.strip_prefix("```") {
            let code: Vec<&str> = lines.by_ref().take_while(|line| *line != "```").collect();
            examples.last_mut().expect(line).blocks.push(Block {
                path: PathBuf::from(format!("example.{extension}")),
                text: code.join("\n") + "\n",
            });
        }
    }
    for example in &mut examples {
        example.results = example.check();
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

fn contents(examples: &[Example]) -> String {
    let mut contents = String::new();
    let mut section = "";
    let mut anchors = HashSet::new();
    for example in examples {
        if section != example.section {
            section = &example.section;
            write!(contents, "\n**{section}**\n\n").unwrap();
        }
        let (mark, title) = (example.mark(), &example.title);
        let anchor = anchor(&format!("{mark} {title}"));
        writeln!(contents, "- {mark} [{title}](#{anchor})").unwrap();
        assert!(anchors.insert(anchor), "two examples are named {title}");
    }
    contents
}

fn generated() -> String {
    let examples = examples();
    let (intro, rest) = DOCUMENT.split_once(CONTENTS).unwrap();
    let (_, body) = rest.split_once("\n## ").unwrap();
    let mut document = format!("{intro}{CONTENTS}{}", contents(&examples));
    let mut parts = format!("\n## {body}");
    for example in &examples {
        let heading = format!("\n### {}\n", example.heading);
        let (before, after) = parts.split_once(&heading).unwrap();
        document.push_str(before);
        document.push_str(&format!("\n### {} {}\n", example.mark(), example.title));
        let mut after = after.to_string();
        for _ in &example.blocks {
            let (_, start) = after.split_once("```").unwrap();
            let (_, end) = start.split_once("\n```\n").unwrap();
            let end = end.to_string();
            document.push_str(&after[..after.len() - end.len()]);
            after = end;
        }
        if !example.results.is_empty() {
            document.push_str(&format!("\n{}\n", example.results.join("\n")));
        }
        let written = after
            .strip_prefix('\n')
            .filter(|rest| rest.starts_with(RESULT));
        parts = written.map_or(after.clone(), |rest| {
            rest.split_inclusive('\n')
                .skip_while(|line| line.starts_with(RESULT))
                .collect()
        });
    }
    document + &parts
}

#[test]
fn document_is_what_the_examples_generate() {
    let generated = generated();
    if env::var("INSTA_UPDATE").is_ok_and(|value| value == "always") {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/examples.md");
        fs::write(path, generated).unwrap();
        return;
    }
    let hint =
        "run `INSTA_UPDATE=always cargo test examples` and read the diff of tests/examples.md";
    for (written, generated) in DOCUMENT.lines().zip(generated.lines()) {
        assert_eq!(written, generated, "{hint}");
    }
    assert_eq!(DOCUMENT, generated, "{hint}");
}

#[test]
fn every_language_and_rule_has_examples() {
    let examples = examples();
    for language in Language::ALL {
        for mark in [OK, NG] {
            assert!(
                examples
                    .iter()
                    .any(|example| example.mark() == mark && example.code().1 == language),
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
