use std::{env, fs};

use regex::Regex;

use crate::directive::{BUILTIN, Directives};
use crate::extract::extract;
use crate::language::Language;

fn page() -> String {
    let mut page = "# Tool directives\n\n<!-- INSTA_UPDATE=always cargo test directives_page writes this file from src/directive.rs -->\n\nThe comments that are built in, with examples. They are exempt from every rule but `forbidden-pattern`, in every language.\n".to_string();
    for group in BUILTIN {
        page += &format!(
            "\n## {}\n\n| Tool | Examples |\n| --- | --- |\n",
            group.title
        );
        for tool in group.tools {
            let examples: Vec<String> = tool
                .examples
                .iter()
                .flat_map(|example| example.lines())
                .map(|line| format!("`{line}`"))
                .collect();
            page += &format!("| {} | {} |\n", tool.name, examples.join("<br>"));
        }
    }
    page
}

#[test]
fn directives_page_is_generated() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/directives.md");
    if env::var("INSTA_UPDATE").is_ok_and(|value| value == "always") {
        fs::write(path, page()).unwrap();
    }
    assert!(
        fs::read_to_string(path).unwrap() == page(),
        "run `INSTA_UPDATE=always cargo test directives_page` and read the diff of {path}"
    );
}

#[test]
fn every_built_in_pattern_has_an_example_and_every_example_is_a_directive() {
    let directives = Directives::new(&[]).unwrap();
    for group in BUILTIN {
        for tool in group.tools {
            let texts: Vec<String> = tool
                .examples
                .iter()
                .map(|example| {
                    let opening = match group.language {
                        Language::Php => "<?php\n",
                        _ => "",
                    };
                    let comments =
                        extract(&format!("{opening}{example}\n"), group.language).comments;
                    assert_eq!(comments.len(), 1, "{example}");
                    comments[0].text.clone()
                })
                .collect();
            for text in &texts {
                assert!(directives.is_match(text), "{text}");
            }
            for pattern in tool.patterns {
                let regex = Regex::new(pattern).unwrap();
                assert!(texts.iter().any(|text| regex.is_match(text)), "{pattern}");
            }
        }
    }
}
