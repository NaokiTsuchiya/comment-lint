use std::collections::HashSet;
use std::fmt::Write;

use crate::repo::{Repo, assert_generated, fixtures};

const DOCUMENT: &str = include_str!("../examples.md");
const CONTENTS: &str = "<!-- INSTA_UPDATE=always cargo test examples writes this list, the marks and the `- Line` lines -->\n";
const RESULT: &str = "- Line ";
const OK: &str = "✅";
const NG: &str = "❌";

struct Block {
    name: String,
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
    fn mark(&self) -> &'static str {
        if self.results.is_empty() { OK } else { NG }
    }

    fn check(&self, repo: &Repo, directory: &str) -> Vec<String> {
        let code = match self.blocks.as_slice() {
            [config, code] => {
                repo.write(&format!("{directory}/comment-lint.toml"), &config.text);
                code
            }
            [code] => code,
            _ => panic!("{}: one block of code, or a config and code", self.title),
        };
        repo.write(&format!("{directory}/{}", code.name), &code.text);
        let report = repo.report(directory, &["check", &code.name]);
        assert_eq!(report["errors"], serde_json::json!([]), "{}", self.title);
        let violations = report["violations"].as_array().unwrap();
        violations
            .iter()
            .map(|found| {
                let [message, rule] = ["message", "rule"].map(|key| found[key].as_str().unwrap());
                format!("{RESULT}{}: {message} (`{rule}`)", found["line"])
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
                name: format!("example.{extension}"),
                text: code.join("\n") + "\n",
            });
        }
    }
    let repo = Repo::new();
    for (index, example) in examples.iter_mut().enumerate() {
        example.results = example.check(&repo, &index.to_string());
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
    assert_generated(&fixtures("examples.md"), &generated());
}
