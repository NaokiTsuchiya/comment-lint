use std::path::PathBuf;

use crate::language::Language;
use crate::rules::RULES;

const DOCUMENT: &str = include_str!("../../tests/examples.md");

#[test]
fn every_language_and_rule_has_examples() {
    let examples: Vec<(&str, Option<Language>)> = DOCUMENT
        .split("\n### ")
        .skip(1)
        .map(|example| {
            let mark = example.split(' ').next().unwrap();
            let mut fences = example.lines().filter_map(|line| line.strip_prefix("```"));
            let extension = fences.rfind(|name| !name.is_empty()).unwrap();
            let path = PathBuf::from(format!("example.{extension}"));
            (mark, Language::from_path(&path))
        })
        .collect();
    for language in Language::ALL {
        for mark in ["✅", "❌"] {
            assert!(
                examples.contains(&(mark, Some(language))),
                "add a {mark} example in {language:?} to tests/examples.md, and one of each for its doc comments if it has them"
            );
        }
    }
    for rule in RULES {
        assert!(
            DOCUMENT.contains(&format!("(`{}`)\n", rule.id)),
            "add an example that {} reports to tests/examples.md",
            rule.id
        );
    }
}
