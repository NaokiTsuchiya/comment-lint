use std::fs;
use std::process::Command;

use serde_json::{Value, json};

const CHECK: &str = include_str!("../schema/check.schema.json");
const LIST: &str = include_str!("../schema/list.schema.json");

fn close_objects(schema: &mut Value) {
    match schema {
        Value::Object(map) => {
            map.values_mut().for_each(close_objects);
            if map.get("type") == Some(&json!("object")) {
                map.insert("additionalProperties".to_string(), json!(false));
            }
        }
        Value::Array(items) => items.iter_mut().for_each(close_objects),
        _ => {}
    }
}

fn assert_valid(schema: &str, instance: &Value) {
    let mut schema: Value = serde_json::from_str(schema).unwrap();
    jsonschema::meta::validate(&schema).unwrap();
    close_objects(&mut schema);
    let validator = jsonschema::validator_for(&schema).unwrap();
    let problems: Vec<String> = validator
        .iter_errors(instance)
        .map(|error| format!("{}: {error}", error.instance_path()))
        .collect();
    assert!(problems.is_empty(), "{problems:#?}\n{instance:#}");
}

fn output(args: &[&str]) -> Value {
    let root = tempfile::tempdir().unwrap();
    let files: [(&str, &[u8]); 4] = [
        ("a.php", b"<?php\n/** prose */\nf(); // note\n$a = 1;\n"),
        ("b.ts", b"a(); /* one\ntwo */\n// three\n"),
        ("broken.php", b"<?php\nfunction ( {\n"),
        ("latin.php", b"<?php\n// \xff\n"),
    ];
    for (name, content) in files {
        fs::write(root.path().join(name), content).unwrap();
    }
    let run = |program: &str, args: &[&str]| {
        Command::new(program)
            .current_dir(root.path())
            .args(args)
            .output()
            .unwrap()
    };
    assert!(run("git", &["init", "-q"]).status.success());
    let output = run(env!("CARGO_BIN_EXE_comment-lint"), args);
    assert_eq!(output.status.code(), Some(2));
    serde_json::from_slice(&output.stdout).unwrap()
}

fn kinds(items: &Value) -> Vec<&str> {
    let items = items.as_array().unwrap();
    items
        .iter()
        .map(|item| item["kind"].as_str().unwrap())
        .collect()
}

#[test]
fn check_output_matches_the_schema() {
    let report = output(&["check", "--format", "json", ".", "missing.php"]);
    assert_eq!(report["violations"].as_array().unwrap().len(), 3);
    assert_eq!(kinds(&report["errors"]), ["read", "syntax", "read"]);
    assert_valid(CHECK, &report);
}

#[test]
fn list_output_matches_the_schema() {
    let report = output(&["list", "--format", "json", ".", "missing.php"]);
    assert_eq!(kinds(&report["comments"]), ["doc", "line", "block", "line"]);
    assert_eq!(kinds(&report["errors"]), ["read", "syntax", "read"]);
    assert_valid(LIST, &report);
}

#[test]
fn empty_output_matches_the_schema() {
    assert_valid(CHECK, &json!({"violations": [], "errors": []}));
    assert_valid(LIST, &json!({"comments": [], "errors": []}));
}
