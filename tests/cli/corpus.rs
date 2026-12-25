use std::fs;

use serde_json::Value;

use crate::repo::{Repo, fixtures};

fn number(item: &Value, key: &str) -> u64 {
    item[key].as_u64().unwrap()
}

fn position(item: &Value) -> String {
    let (line, end_line) = (number(item, "line"), number(item, "end_line"));
    format!("{line}-{end_line}:{}", number(item, "column"))
}

#[test]
fn corpus_output_matches_the_snapshots() {
    let corpus = fixtures("corpus");
    let repo = Repo::new();
    repo.copy(&corpus, "");
    let mut names: Vec<String> = fs::read_dir(corpus)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    let report = |args: &[&str]| -> Value {
        let report = repo.report(".", args);
        assert_eq!(report["errors"], serde_json::json!([]), "{args:?}");
        report
    };
    for name in names.iter().filter(|name| *name != "comment-lint.toml") {
        let check = report(&["check", name]);
        let all = report(&["list", "--all", name]);
        let judged = report(&["list", name]);
        let judged: Vec<String> = judged["comments"]
            .as_array()
            .unwrap()
            .iter()
            .map(position)
            .collect();

        let mut lines = vec!["check".to_string()];
        for violation in check["violations"].as_array().unwrap() {
            lines.push(format!(
                "  {} {}: {}",
                position(violation),
                violation["rule"].as_str().unwrap(),
                violation["message"].as_str().unwrap()
            ));
        }
        lines.push("list --all (* is left out without --all)".to_string());
        for comment in all["comments"].as_array().unwrap() {
            let mark = match judged.contains(&position(comment)) {
                true => ' ',
                false => '*',
            };
            let place = match comment["trailing"].as_bool().unwrap() {
                true => format!(" after {}", comment["code"]),
                false => String::new(),
            };
            lines.push(format!(
                "{mark} {} {}{place}: {}",
                position(comment),
                comment["kind"].as_str().unwrap(),
                comment["text"]
            ));
        }
        insta::with_settings!({
            snapshot_path => fixtures("snapshots"),
            prepend_module_to_snapshot => false,
        }, {
            insta::assert_snapshot!(name.replace('.', "_"), lines.join("\n"));
        });
    }
}
