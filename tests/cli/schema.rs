use serde_json::{Value, json};

use crate::repo::Repo;

const CHECK: &str = include_str!("../../schema/check.schema.json");
const LIST: &str = include_str!("../../schema/list.schema.json");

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

pub fn assert_valid(command: &str, instance: &Value) {
    let schema = match command {
        "check" => CHECK,
        "list" => LIST,
        _ => panic!("{command} has no JSON output"),
    };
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

fn output(command: &str) -> Value {
    let repo = Repo::new();
    repo.write("a.php", "<?php\n/** prose */\nf(); // note\n$a = 1;\n")
        .write("b.ts", "a(); /* one\ntwo */\n// three\n")
        .write("broken.php", "<?php\nfunction ( {\n")
        .write("hidden.sh", "echo \"never closed\n# hidden\n")
        .write("latin.php", b"<?php\n// \xff\n");
    repo.report(".", &[command, ".", "missing.php"])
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
    let report = output("check");
    assert_eq!(report["violations"].as_array().unwrap().len(), 3);
    assert_eq!(
        kinds(&report["errors"]),
        ["read", "syntax", "unread", "read"]
    );
}

#[test]
fn list_output_matches_the_schema() {
    let report = output("list");
    assert_eq!(kinds(&report["comments"]), ["doc", "line", "block", "line"]);
    assert_eq!(
        kinds(&report["errors"]),
        ["read", "syntax", "unread", "read"]
    );
}

#[test]
fn empty_output_matches_the_schema() {
    assert_valid("check", &json!({"violations": [], "errors": []}));
    assert_valid("list", &json!({"comments": [], "errors": []}));
}
