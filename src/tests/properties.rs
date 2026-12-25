use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use crate::config::{Config, Settings};
use crate::extract::{Kind, extract};
use crate::git::parse_added;
use crate::language::Language;
use crate::rules::{RULES, Violation, check, runs};
use proptest::prelude::*;
use proptest::test_runner::{Config as Runner, RngSeed};

fn runner(cases: u32) -> Runner {
    Runner {
        cases,
        rng_seed: RngSeed::Fixed(0x636f_6d6d_656e_7421),
        failure_persistence: None,
        ..Runner::default()
    }
}

// compiling the regexes takes most of the time of a case, so do not repeat it
fn settings(config: &str) -> Arc<Settings> {
    static CACHE: LazyLock<Mutex<HashMap<String, Arc<Settings>>>> = LazyLock::new(Mutex::default);
    let mut cache = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    cache
        .entry(config.to_string())
        .or_insert_with(|| Arc::new(Config::parse(config).unwrap().compile().unwrap()))
        .clone()
}

fn violations(source: &str, language: Language, config: &str) -> Vec<Violation> {
    check(
        source,
        language,
        &extract(source, language).comments,
        &settings(config),
    )
}

fn language() -> impl Strategy<Value = Language> {
    proptest::sample::select(Language::ALL.to_vec())
}

fn noise() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        Just("#"),
        Just("//"),
        Just("/*"),
        Just("*/"),
        Just("/**"),
        Just("///"),
        Just("//!"),
        Just("\""),
        Just("'"),
        Just("`"),
        Just("\n"),
        Just("\r\n"),
        Just(" "),
        Just("<?php"),
        Just("<<<EOT"),
        Just("EOT;"),
        Just("<<EOT"),
        Just("EOT"),
        Just("{"),
        Just("}"),
        Just("["),
        Just("]"),
        Just("="),
        Just(":"),
        Just(","),
        Just(";"),
        Just("x"),
        Just("1"),
        Just("値"),
        Just("🙂"),
        Just("@param"),
        Just("|"),
        Just("-"),
        Just("\\"),
        Just("$"),
        Just("# /// x\n"),
        Just("# ///\n"),
        Just("\t"),
    ];
    proptest::collection::vec(piece, 0..40).prop_map(|pieces| pieces.concat())
}

#[derive(Debug, Clone)]
struct Hunk {
    before: Vec<String>,
    removed: Vec<String>,
    added: Vec<String>,
    after: Vec<String>,
    gap: usize,
    no_newline: bool,
}

#[derive(Debug, Clone)]
struct FileDiff {
    name: String,
    deleted: bool,
    hunks: Vec<Hunk>,
}

fn body_line() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("x".to_string()),
        Just("++ b/other.ts".to_string()),
        Just("-- a/other.ts".to_string()),
        Just("@@ -1,9 +1,9 @@".to_string()),
        Just("diff --git a/x b/x".to_string()),
        Just("\\ No newline at end of file".to_string()),
        Just(String::new()),
        "[ -~]{0,12}",
    ]
}

fn context() -> impl Strategy<Value = Vec<String>> {
    prop_oneof![
        3 => Just(Vec::new()),
        1 => proptest::collection::vec(body_line(), 1..3),
    ]
}

fn hunk() -> impl Strategy<Value = Hunk> {
    (
        context(),
        proptest::collection::vec(body_line(), 0..4),
        proptest::collection::vec(body_line(), 0..4),
        context(),
        1usize..20,
        any::<bool>(),
    )
        .prop_filter("a hunk changes something", |(_, removed, added, ..)| {
            !removed.is_empty() || !added.is_empty()
        })
        .prop_map(|(before, removed, added, after, gap, no_newline)| Hunk {
            before,
            removed,
            added,
            after,
            gap,
            no_newline,
        })
}

fn file_name() -> impl Strategy<Value = String> {
    let part = prop_oneof![
        Just("a"),
        Just("b"),
        Just("dir/"),
        Just(" "),
        Just("\""),
        Just("\\"),
        Just("\t"),
        Just("あ"),
        Just("."),
        Just("-"),
        Just("b/"),
    ];
    proptest::collection::vec(part, 1..6)
        .prop_map(|parts| format!("f{}.ts", parts.concat()))
        .prop_filter("a file name does not end a directory", |name| {
            !name.contains("/.")
        })
}

fn file_diff() -> impl Strategy<Value = FileDiff> {
    (
        file_name(),
        any::<bool>(),
        proptest::collection::vec(hunk(), 0..4),
    )
        .prop_map(|(name, deleted, hunks)| FileDiff {
            name,
            deleted,
            hunks,
        })
}

fn quote(name: &str, octal: bool) -> String {
    let special = |c: char| c == '"' || c == '\\' || c.is_control() || (octal && !c.is_ascii());
    if !name.chars().any(special) {
        return name.to_string();
    }
    let mut quoted = String::from("\"");
    for byte in name.bytes() {
        match byte {
            b'"' => quoted.push_str("\\\""),
            b'\\' => quoted.push_str("\\\\"),
            b'\t' => quoted.push_str("\\t"),
            byte if byte >= 0x80 && octal => quoted.push_str(&format!("\\{byte:03o}")),
            byte if byte >= 0x80 => {
                return format!(
                    "\"{}\"",
                    name.replace('\\', "\\\\")
                        .replace('"', "\\\"")
                        .replace('\t', "\\t")
                );
            }
            byte => quoted.push(byte as char),
        }
    }
    quoted.push('"');
    quoted
}

fn label(prefix: &str, name: &str, octal: bool) -> String {
    let quoted = quote(&format!("{prefix}{name}"), octal);
    let tab = if !quoted.starts_with('"') && name.contains(' ') {
        "\t"
    } else {
        ""
    };
    format!("{quoted}{tab}")
}

fn render(files: &[FileDiff], octal: bool) -> (String, BTreeMap<PathBuf, Vec<(usize, usize)>>) {
    let mut diff = String::new();
    let mut expected: BTreeMap<PathBuf, Vec<(usize, usize)>> = BTreeMap::new();
    for file in files {
        diff.push_str(&format!(
            "diff --git {} {}\n",
            label("a/", &file.name, octal),
            label("b/", &file.name, octal)
        ));
        diff.push_str("index 0000000..1111111 100644\n");
        diff.push_str(&format!("--- {}\n", label("a/", &file.name, octal)));
        let destination = if file.deleted {
            "/dev/null".to_string()
        } else {
            label("b/", &file.name, octal)
        };
        diff.push_str(&format!("+++ {destination}\n"));
        let (mut old_line, mut new_line) = (0, 0);
        for hunk in &file.hunks {
            old_line += hunk.gap;
            new_line += hunk.gap;
            let shared = hunk.before.len() + hunk.after.len();
            let old_count = shared + hunk.removed.len();
            let new_count = shared + hunk.added.len();
            let old_start = if old_count == 0 {
                old_line - 1
            } else {
                old_line
            };
            let new_start = if new_count == 0 {
                new_line - 1
            } else {
                new_line
            };
            let range = |start: usize, count: usize| {
                if count == 1 {
                    start.to_string()
                } else {
                    format!("{start},{count}")
                }
            };
            diff.push_str(&format!(
                "@@ -{} +{} @@ context\n",
                range(old_start, old_count),
                range(new_start, new_count)
            ));
            for line in &hunk.before {
                diff.push_str(&context_line(line));
            }
            for line in &hunk.removed {
                diff.push_str(&format!("-{line}\n"));
            }
            if hunk.no_newline && !hunk.removed.is_empty() {
                diff.push_str("\\ No newline at end of file\n");
            }
            for line in &hunk.added {
                diff.push_str(&format!("+{line}\n"));
            }
            for line in &hunk.after {
                diff.push_str(&context_line(line));
            }
            if !file.deleted && !hunk.added.is_empty() {
                let first = new_line + hunk.before.len();
                expected
                    .entry(PathBuf::from(&file.name))
                    .or_default()
                    .push((first, first + hunk.added.len() - 1));
            }
            old_line += old_count;
            new_line += new_count;
        }
    }
    (diff, expected)
}

fn context_line(line: &str) -> String {
    if line.is_empty() {
        "\n".to_string()
    } else {
        format!(" {line}\n")
    }
}

fn unique_names(files: &[FileDiff]) -> bool {
    let mut names: Vec<&str> = files.iter().map(|file| file.name.as_str()).collect();
    names.sort_unstable();
    names.windows(2).all(|pair| pair[0] != pair[1])
}

proptest! {
    #![proptest_config(runner(400))]

    #[test]
    fn added_ranges_match_the_rendered_diff(
        files in proptest::collection::vec(file_diff(), 0..5).prop_filter("names are unique", |files| unique_names(files)),
        octal in any::<bool>(),
    ) {
        let (diff, expected) = render(&files, octal);
        let parsed: BTreeMap<PathBuf, Vec<(usize, usize)>> = parse_added(&diff).into_iter().collect();
        prop_assert_eq!(parsed, expected, "{}", diff);
    }

    #[test]
    fn extraction_holds_its_invariants_on_any_input(source in noise(), language in language()) {
        let extraction = extract(&source, language);
        let lines: Vec<&str> = source.split('\n').collect();
        let mut previous = (0, 0);
        for comment in &extraction.comments {
            prop_assert!(comment.line >= 1 && comment.line <= comment.end_line);
            prop_assert!(comment.end_line <= lines.len());
            prop_assert!((comment.line, comment.column) > previous);
            previous = (comment.line, comment.column);
            prop_assert!(lines[comment.line - 1].starts_with(&comment.code));
            prop_assert_eq!(comment.column, comment.code.chars().count() + 1);
            let before = comment.code.trim();
            prop_assert_eq!(comment.trailing, !(before.is_empty() || comment.jsx_child && before == "{"));
            prop_assert!(!comment.after_literal || comment.trailing);
            let doc_capable = matches!(language, Language::Php | Language::TypeScript | Language::Tsx | Language::JavaScript | Language::Rust);
            prop_assert!(comment.kind != Kind::Doc || doc_capable);
        }
    }

    #[test]
    fn violations_point_at_comments_in_order(source in noise(), language in language()) {
        let config = "[rules.required-pattern]\npattern = 'x'\n[rules.forbidden-pattern]\npatterns = ['1']\n";
        let comments = extract(&source, language).comments;
        let found = check(&source, language, &comments, &settings(config));
        let ids: Vec<&str> = RULES.iter().map(|rule| rule.id).collect();
        for pair in found.windows(2) {
            prop_assert!((pair[0].line, pair[0].column) <= (pair[1].line, pair[1].column));
        }
        for violation in &found {
            prop_assert!(ids.contains(&violation.rule));
            prop_assert!(violation.line <= violation.end_line);
            prop_assert!(comments.iter().any(|comment| (comment.line, comment.column) == (violation.line, violation.column)));
            prop_assert!(comments.iter().any(|comment| comment.end_line == violation.end_line));
        }
    }

    #[test]
    fn runs_hold_each_standalone_line_comment_once(source in noise(), language in language()) {
        let settings = settings("");
        let comments = extract(&source, language).comments;
        let found = runs(&source, language, &comments, &settings);
        let mut starts = Vec::new();
        for run in &found {
            for pair in run.comments.windows(2) {
                prop_assert_eq!(pair[0].end_line + 1, pair[1].line);
            }
            for comment in &run.comments {
                prop_assert!(!comment.trailing && comment.is_line_like());
                prop_assert!(!settings.directives.is_match(&comment.text));
                starts.push(comment.span.start);
            }
            let joined = run.joined();
            let (first, last) = (run.comments[0], run.comments[run.comments.len() - 1]);
            prop_assert_eq!((joined.line, joined.column, joined.kind), (first.line, first.column, first.kind));
            prop_assert_eq!((joined.end_line, joined.span), (last.end_line, first.span.start..last.span.end));
            let texts: Vec<&str> = joined.text.split('\n').collect();
            let lines: Vec<&str> = run.comments.iter().flat_map(|comment| comment.text.split('\n')).collect();
            prop_assert_eq!(texts, lines);
        }
        let standalone = comments
            .iter()
            .filter(|comment| comment.kind == Kind::Line && !comment.trailing)
            .filter(|comment| !settings.directives.is_match(&comment.text));
        for comment in standalone {
            prop_assert!(starts.contains(&comment.span.start), "{:?}", comment);
        }
        let total = starts.len();
        starts.sort_unstable();
        starts.dedup();
        prop_assert_eq!(starts.len(), total);
    }

    #[test]
    fn disabled_rules_report_nothing(source in noise(), language in language()) {
        let config = "[rules.block-comment]\nenabled = false\n[rules.docblock]\nenabled = false\n[rules.file-header]\nenabled = false\n[rules.max-lines]\nenabled = false\n[rules.trailing-note]\nenabled = false\n";
        prop_assert_eq!(violations(&source, language, config), []);
    }
}

fn word() -> impl Strategy<Value = String> {
    "[a-z]{1,8}"
}

proptest! {
    #![proptest_config(runner(200))]

    #[test]
    fn runs_longer_than_max_are_reported_once_at_their_first_line(
        runs in proptest::collection::vec((1usize..6, any::<bool>()), 1..6),
        max in 1usize..5,
    ) {
        let mut source = String::from("start = 0\n");
        let mut expected = Vec::new();
        let mut line = 1;
        for (index, (length, blank_before)) in runs.iter().enumerate() {
            if *blank_before {
                source.push('\n');
                line += 1;
            }
            if *length > max {
                expected.push((line + 1, "max-lines"));
            }
            for _ in 0..*length {
                source.push_str("# note\n");
            }
            source.push_str(&format!("key{index} = 1\n"));
            line += length + 1;
        }
        let config = format!("[rules.max-lines]\nmax = {max}\n");
        let found: Vec<(usize, &str)> = violations(&source, Language::Toml, &config).iter().map(|v| (v.line, v.rule)).collect();
        prop_assert_eq!(found, expected, "{}", source);
    }

    #[test]
    fn a_run_needs_one_line_with_the_required_pattern(
        runs in proptest::collection::vec(proptest::collection::vec(any::<bool>(), 1..3), 1..6),
    ) {
        let mut source = String::from("start: 0\n");
        let mut expected = Vec::new();
        let mut line = 1;
        for (index, run) in runs.iter().enumerate() {
            if !run.iter().any(|matches| *matches) {
                expected.push((line + 1, "required-pattern"));
            }
            for matches in run {
                source.push_str(if *matches { "# must not change\n" } else { "# plain\n" });
            }
            source.push_str(&format!("key{index}: 1\n"));
            line += run.len() + 1;
        }
        let config = "[rules.required-pattern]\npattern = 'must not'\n";
        let found: Vec<(usize, &str)> = violations(&source, Language::Yaml, config).iter().map(|v| (v.line, v.rule)).collect();
        prop_assert_eq!(found, expected, "{}", source);
    }

    #[test]
    fn only_comments_before_code_and_a_blank_line_are_headers(
        length in 1usize..3,
        detached in any::<bool>(),
        leading_blank in any::<bool>(),
        code_first in any::<bool>(),
    ) {
        let mut source = String::new();
        if leading_blank { source.push('\n'); }
        if code_first { source.push_str("a = 1\n"); }
        let first = source.matches('\n').count() + 1;
        for _ in 0..length { source.push_str("# note\n"); }
        if detached { source.push('\n'); }
        source.push_str("b = 2\n");
        let found: Vec<(usize, &str)> = violations(&source, Language::Toml, "").iter().map(|v| (v.line, v.rule)).collect();
        let expected = if detached && !code_first { vec![(first, "file-header")] } else { vec![] };
        prop_assert_eq!(found, expected, "{}", source);
    }

    #[test]
    fn notes_are_limited_by_characters(length in 1usize..12, max in 1usize..12, wide in any::<bool>()) {
        let note = if wide { "値" } else { "v" }.repeat(length);
        let source = format!("x = 1 # {note}\n");
        let config = format!("[rules.trailing-note]\nmax-length = {max}\n");
        let found = violations(&source, Language::Toml, &config);
        prop_assert_eq!(found.len(), usize::from(length > max));
    }

    #[test]
    fn forbidden_words_are_excused_only_inside_an_exception(
        words in proptest::collection::vec(prop_oneof![Just("old"), Just("bold"), Just("new"), Just("olden")], 1..6),
    ) {
        let source = format!("x = 1\n# {}\ny = 2\n", words.join(" "));
        let config = "[rules.forbidden-pattern]\npatterns = ['old']\nexcept = ['bold']\n";
        let found = violations(&source, Language::Toml, config);
        let expected = words.iter().any(|word| *word == "old" || *word == "olden");
        prop_assert_eq!(found.len(), usize::from(expected), "{}", source);
    }

    #[test]
    fn tags_with_balanced_brackets_span_lines(
        fields in proptest::collection::vec((word(), prop_oneof![Just("int"), Just("list<string>"), Just("array{a: int}"), Just("callable(int): void"), Just("(x: number) => void")]), 0..4),
        open in prop_oneof![Just(("array{", "}")), Just(("array<", ">")), Just(("{{", "}}")), Just(("callable(", ")"))],
        prose_after in any::<bool>(),
    ) {
        let mut source = String::from("<?php\n/**\n");
        source.push_str(&format!(" * @param {}\n", open.0));
        for (name, kind) in &fields {
            source.push_str(&format!(" *     {name}: {kind},\n"));
        }
        source.push_str(&format!(" * {} $value\n", open.1));
        if prose_after { source.push_str(" * prose\n"); }
        source.push_str(" */\nfunction f() {}\n");
        let found: Vec<(usize, &str)> = violations(&source, Language::Php, "").iter().map(|v| (v.line, v.rule)).collect();
        let expected = if prose_after { vec![(2, "docblock")] } else { vec![] };
        prop_assert_eq!(found, expected, "{}", source);
    }

    #[test]
    fn strings_never_hold_comments(marker in prop_oneof![Just("#"), Just("//"), Just("/*")], text in word(), language in language()) {
        let body = format!("{marker} {text}");
        let source = match language {
            Language::Php => format!("<?php\n$a = '{body}';\n$b = \"{body}\";\n$c = <<<EOT\n{body}\nx\nEOT;\n"),
            Language::TypeScript | Language::Tsx | Language::JavaScript => format!("const a = '{body}';\nconst b = \"{body}\";\nconst c = `\n{body}\n`;\n"),
            Language::Python => format!("a = '{body}'\nb = f\"{body}\"\nc = \"\"\"\n{body}\n\"\"\"\n"),
            Language::Rust => format!("const A: &str = \"{body}\";\nconst B: &str = r#\"\n{body}\n\"#;\nconst C: &[u8] = b\"{body}\";\n"),
            Language::Yaml => format!("a: '{body}'\nb: \"{body}\"\nc: |\n  {body}\n"),
            Language::Hcl => format!("a = \"{body}\"\nb = <<EOT\n{body}\nEOT\n"),
            Language::Toml => format!("a = '{body}'\nb = \"{body}\"\nc = \"\"\"\n{body}\n\"\"\"\n"),
            Language::Shell => format!("a='{body}'\nb=\"{body}\"\ncat <<EOT\n{body}\nEOT\necho \"${{b#x}}\" \"$#\"\n"),
            Language::Dockerfile => format!("FROM a\nENV A=\"{body}\"\nLABEL b='{body}'\nRUN echo \"{body}\" '{body}'\nRUN <<EOT\n{body}\nEOT\n"),
        };
        let extraction = extract(&source, language);
        prop_assert!(!extraction.syntax_error, "{}", source);
        prop_assert_eq!(extraction.comments, [], "{}", source);
    }
}
