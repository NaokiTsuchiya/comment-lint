use std::path::{Path, PathBuf};
use std::{env, fs};

use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind, strip_shebang, tokenize};
use serde_json::{Map, Value, json};

fn comment_lines(source: &str) -> Vec<usize> {
    let mut position = strip_shebang(source).unwrap_or(0);
    let mut line = 1;
    let mut lines = Vec::new();
    for token in tokenize(&source[position..], FrontmatterAllowed::No) {
        let end = position + token.len as usize;
        let last = line + source[position..end].matches('\n').count();
        if let TokenKind::LineComment { .. } | TokenKind::BlockComment { .. } = token.kind {
            lines.extend(line..=last);
        }
        (position, line) = (end, last);
    }
    lines
}

fn main() {
    let root = PathBuf::from(env::args_os().nth(1).expect("a directory"));
    let mut found = Map::new();
    let mut pending = vec![root.clone()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension() == Some("rs".as_ref()) {
                found.insert(name(&root, &path), read(&path));
            }
        }
    }
    println!("{}", Value::Object(found));
}

fn name(root: &Path, path: &Path) -> String {
    path.strip_prefix(root).unwrap().to_str().unwrap().into()
}

fn read(path: &Path) -> Value {
    let source = fs::read_to_string(path).unwrap();
    let source = source.strip_prefix('\u{feff}').unwrap_or(&source);
    json!({"ok": true, "lines": comment_lines(source)})
}
