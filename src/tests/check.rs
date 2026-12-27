use std::path::Path;

use crate::config::{Config, Settings};
use crate::extract::extract;
use crate::language::Language;
use crate::rules::{RULES, check, list};

const STRICT: &str = r#"
[rules.required-pattern]
pattern = 'ないこと'

[rules.forbidden-pattern]
patterns = ['以前は|かつて|当初|従来|実測|旧']
except = ['復旧']

[rules.trailing-note]
forbidden = ['。']

[[rules.trailing-note.allow]]
code = '^\s*(actions|contents|id-token|pull-requests):\s*(read|write|none)\s*$'

[[rules.trailing-note.allow]]
code = '^\s*(-\s+)?uses:\s*\S+@[0-9a-f]{40}\s*$'
text = '^v?\d+(\.\d+)*$'
message = "version only"
"#;

const SHA: &str = "3d3c42e5aac5ba805825da76410c181273ba90b1";

fn settings(config: &str) -> Settings {
    Config::parse(config).unwrap().compile().unwrap()
}

fn found_with(config: &str, source: &str, language: Language) -> Vec<(usize, &'static str)> {
    let extraction = extract(source, language);
    assert!(!extraction.syntax_error, "{source}");
    check(source, language, &extraction.comments, &settings(config))
        .into_iter()
        .map(|violation| (violation.line, violation.rule))
        .collect()
}

fn found(source: &str, language: Language) -> Vec<(usize, &'static str)> {
    found_with(STRICT, source, language)
}

#[test]
fn constraint_comment_up_to_two_lines_passes() {
    let source = "resource \"a\" \"b\" {\n  # depends_on を外さないこと。削除時に attachment を先に消さないと、\n  # assignment が不整合になる。\n  depends_on = []\n}\n";
    assert_eq!(found(source, Language::Hcl), []);
}

#[test]
fn prose_comment_needs_the_required_pattern() {
    assert_eq!(
        found("a = 1\n# デプロイに必要。\nb = 2\n", Language::Hcl),
        [(2, "required-pattern")]
    );
    assert_eq!(
        found("a();\n// 結果を取得する\nb();\n", Language::TypeScript),
        [(2, "required-pattern")]
    );
    assert_eq!(
        found("a = 1\n# 説明", Language::Toml),
        [(2, "required-pattern")]
    );
}

#[test]
fn groups_are_limited_to_two_lines_and_split_by_blank_lines() {
    assert_eq!(
        found(
            "a = 1\n# x を外さないこと。\n# 理由 1\n# 理由 2\nb = 2\n",
            Language::Hcl
        ),
        [(2, "max-lines")]
    );
    assert_eq!(
        found(
            "a = 1\n# x を外さないこと。\n\n# y を消さないこと。\n# 理由\nb = 2\n",
            Language::Hcl
        ),
        []
    );
}

#[test]
fn file_header_is_reported_even_in_the_required_form() {
    assert_eq!(
        found("# この設定を変えないこと。\n\na = 1\n", Language::Hcl),
        [(1, "file-header")]
    );
    assert_eq!(found("# 全体の説明\n", Language::Hcl), [(1, "file-header")]);
    assert_eq!(found("# 全体の説明", Language::Hcl), [(1, "file-header")]);
    assert_eq!(
        found("# 全体の説明\n   \na = 1\n", Language::Hcl),
        [(1, "file-header")]
    );
    assert_eq!(
        found("  \n# 全体の説明\n\na = 1\n", Language::Hcl),
        [(2, "file-header")]
    );
    assert_eq!(
        found(
            "# x を外さないこと。理由。\nprovider \"google\" {}\n",
            Language::Hcl
        ),
        []
    );
}

#[test]
fn preamble_lines_do_not_hide_a_file_header() {
    assert_eq!(
        found(
            "<?php\n// 全体の説明\n\ndeclare(strict_types=1);\n",
            Language::Php
        ),
        [(2, "file-header")]
    );
    assert_eq!(
        found(
            "#!/usr/bin/env node\n// 全体の説明\n\nmain();\n",
            Language::JavaScript
        ),
        [(2, "file-header")]
    );
    assert_eq!(
        found("---\n# 全体の説明\n\na: 1\n", Language::Yaml),
        [(2, "file-header")]
    );
    assert_eq!(
        found(
            "#!/usr/bin/env python3\n# 全体の説明\n\nimport a\n",
            Language::Python
        ),
        [(2, "file-header")]
    );
    assert_eq!(
        found("#!/bin/sh\n# 全体の説明\n\nmain\n", Language::Shell),
        [(2, "file-header")]
    );
    assert_eq!(
        found(
            "# syntax=docker/dockerfile:1\n# 全体の説明\n\nFROM a\n",
            Language::Dockerfile
        ),
        [(2, "file-header")]
    );
    assert_eq!(
        found(
            "# syntax=docker/dockerfile:1\n# escape=`\n# check=skip=all\n\nFROM a\n# hadolint ignore=DL3018\nRUN b\n",
            Language::Dockerfile
        ),
        []
    );
    assert_eq!(
        found(
            "<?php\n\ndeclare(strict_types=1);\n// x しないこと。\nf();\n",
            Language::Php
        ),
        []
    );
}

#[test]
fn directives_and_their_reason_lines_pass() {
    let source =
        "secrets:\n  # 全 job から読める値。\n  # jactionlint ignore=secrets-outside-env\n  X: y\n";
    assert_eq!(found(source, Language::Yaml), []);
    let source = "#trivy:ignore:AVD-AWS-0089\nresource \"a\" \"b\" {}\nx = 1 # tflint-ignore: terraform_unused_declarations\n";
    assert_eq!(found(source, Language::Hcl), []);
    assert_eq!(
        found(
            "a = 1\n# 1\n# 2\n# 3\n# trivy:ignore:AVD-AWS-0089\nb = 2\n",
            Language::Hcl
        ),
        [(2, "max-lines")]
    );
}

#[test]
fn python_tool_comments_pass() {
    let source = "#!/usr/bin/env python3\n# /// script\n# requires-python = \">=3.12\"\n# dependencies = [\"a\"]\n# ///\n\nimport a  # noqa: F401\nf(a)  # type: ignore[arg-type]\n";
    assert_eq!(found(source, Language::Python), []);
    let source = "# /// script\n# a\n# b\n# ///\n# 1\n# 2\n# 3\nx = 1\n";
    assert_eq!(found(source, Language::Python), [(5, "max-lines")]);
}

#[test]
fn rust_doc_comments_are_docblocks_without_tags() {
    let source = "//! Crate.\n\n/// 1\n/// 2\n/// 3\nfn f() {}\n\n/// @param x\nfn g() {}\n\n///\nfn h() {}\n";
    let docblock = |line| (line, "docblock");
    assert_eq!(
        found(source, Language::Rust),
        [docblock(1), docblock(3), docblock(8), docblock(11)]
    );
    let allowed_in_php = "/** @param x */\nfn f() {}\n";
    assert_eq!(found(allowed_in_php, Language::Rust), [docblock(1)]);
    assert_eq!(
        found_with(
            "[rules.docblock]\nenabled = false\n",
            source,
            Language::Rust
        ),
        []
    );
}

#[test]
fn rust_headers_and_notes() {
    assert_eq!(
        found(
            "#!/usr/bin/env x\n// 全体の説明\n\nfn f() {}\n",
            Language::Rust
        ),
        [(2, "file-header")]
    );
    assert_eq!(
        found(
            "#![allow(unused)]\n// 説明しないこと\n\nfn f() {}\n",
            Language::Rust
        ),
        []
    );
    let source = "const A: u64 = 60; // 秒\nconst B: f64 = -1.5; // 注記\nconst C: &str = r\"x\"; // 注記\nconst D: char = 'x'; // 注記\nconst E: &str = \"x\"; // 注記\nconst F: bool = true; // 注記\nfn f() {} // 注記\n";
    assert_eq!(
        found(source, Language::Rust),
        [(6, "trailing-note"), (7, "trailing-note")]
    );
}

#[test]
fn trailing_notes_follow_literals_only() {
    let source = "x = {\n  ids = [\"12345678\"] # x\n  max = \"7776000s\" # 90 days\n  retries = 3 # 回\n  list = [\n    \"12345678\", # bot\n  ]\n  timeout = 1000 # ms\n}\n";
    assert_eq!(found(source, Language::Hcl), [(2, "trailing-note")]);
    assert_eq!(
        found("run: make # ビルドする\n", Language::Yaml),
        [(1, "trailing-note")]
    );
    assert_eq!(
        found("name: 'ab' # bot\nretries: 30 # 回\n", Language::Yaml),
        []
    );
    assert_eq!(
        found(
            "const a = {\n  retries: 3,// 回\n};\nconst b = 60; // 秒\n",
            Language::TypeScript
        ),
        []
    );
    assert_eq!(
        found(
            "interface A {\n  timeout: number; // ミリ秒\n}\n",
            Language::TypeScript
        ),
        [(2, "trailing-note")]
    );
    assert_eq!(
        found(
            "<?php\nconst A = 60; // 秒\n$b = ['k' => 'v', // 注記\n];\n$c = f(); // 呼ぶ\n",
            Language::Php
        ),
        [(5, "trailing-note")]
    );
    let source = "A = 60  # 秒\nB = 'x'  # 注記\nC = 'a' 'b'  # 注記\nD = -1.5  # 注記\nE = {\n    'a': 1,  # 注記\n}\nF = None  # 注記\nG = f()  # 注記\n";
    assert_eq!(
        found(source, Language::Python),
        [(8, "trailing-note"), (9, "trailing-note")]
    );
    let source = "PORT=8080 # 番\nA=\"x\" # 注記\nB='x' # 注記\nC=$'x' # 注記\nsleep 5 # 秒\nD=x # 注記\nE=(1 2) # 注記\nrun; # 注記\n";
    assert_eq!(
        found(source, Language::Shell),
        [
            (6, "trailing-note"),
            (7, "trailing-note"),
            (8, "trailing-note")
        ]
    );
}

#[test]
fn trailing_notes_follow_templates_and_dates() {
    let source = "const a = `x`; // 注記\nconst b = `x${a}`; // 注記\nf(`x`); // 注記\nconst c = tag`x`; // 注記\nconst d = [\n  `x`, // 注記\n];\n";
    let expected = [(3, "trailing-note"), (4, "trailing-note")];
    for language in [Language::TypeScript, Language::Tsx, Language::JavaScript] {
        assert_eq!(found(source, language), expected);
    }
    assert_eq!(
        found("type A = `x${string}`; // 注記\n", Language::TypeScript),
        []
    );
    let source = "a: 2020-01-01 # 注記\nb: 2020-01-01T00:00:00Z # 注記\nc: 2020-01-01 09:00:00.5 +09:00 # 注記\nd:\n  - 2020-01-01 # 注記\ne: [2020-01-01] # 注記\nf: v2020-01-01 # 注記\ng: 2020-01-01-rc # 注記\n";
    assert_eq!(
        found(source, Language::Yaml),
        [
            (6, "trailing-note"),
            (7, "trailing-note"),
            (8, "trailing-note")
        ]
    );
}

#[test]
fn trailing_notes_stay_short() {
    assert_eq!(
        found(&format!("x = 1 # {}\n", "a".repeat(60)), Language::Toml),
        []
    );
    assert_eq!(
        found(&format!("x = 1 # {}\n", "a".repeat(61)), Language::Toml),
        [(1, "trailing-note")]
    );
    assert_eq!(
        found(
            "x = \"1\" # これは取得方法を説明する長い文です。\n",
            Language::Toml
        ),
        [(1, "trailing-note")]
    );
}

#[test]
fn allowed_lines_take_any_note_or_only_the_given_form() {
    let ok = format!(
        "permissions:\n  contents: read # checkout\nsteps:\n  - uses: actions/checkout@{SHA} # v7.0.1\n  -   uses: actions/checkout@{SHA}  # 7.0.1\n"
    );
    assert_eq!(found(&ok, Language::Yaml), []);
    assert_eq!(
        found("foo-contents: read # x\n", Language::Yaml),
        [(1, "trailing-note")]
    );
    assert_eq!(
        found("contents: readonly # x\n", Language::Yaml),
        [(1, "trailing-note")]
    );
    let extraction_source = format!("- uses: actions/checkout@{SHA} # latest v7\n");
    let extraction = extract(&extraction_source, Language::Yaml);
    let violations = check(
        &extraction_source,
        Language::Yaml,
        &extraction.comments,
        &settings(STRICT),
    );
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].message, "version only");
}

#[test]
fn notes_in_github_actions_need_no_config() {
    let source = format!(
        "permissions:\n  contents: read # checkout\nsteps:\n  - uses: actions/checkout@{SHA} # v7.0.1\n  - uses: actions/checkout@{SHA} # latest\n"
    );
    assert_eq!(
        found_with("", &source, Language::Yaml),
        [(5, "trailing-note")]
    );
    let config = "[rules.trailing-note]\nmax-length = 5\nforbidden = ['^v']\n";
    assert_eq!(
        found_with(config, &source, Language::Yaml),
        [(2, "trailing-note"), (5, "trailing-note")]
    );
    let config = "[[rules.trailing-note.allow]]\ncode = 'uses:|contents:'\ntext = '^pinned$'\n";
    assert_eq!(
        found_with(config, &source, Language::Yaml),
        [
            (2, "trailing-note"),
            (4, "trailing-note"),
            (5, "trailing-note")
        ]
    );
    for (source, language) in [
        (format!("uses: a@{SHA} # v1\n"), Language::Shell),
        ("contents: read # checkout\n".to_string(), Language::Shell),
    ] {
        assert_eq!(
            found_with("", &source, language),
            [(1, "trailing-note")],
            "{source}"
        );
    }
}

#[test]
fn a_note_that_misses_the_allowed_form_falls_back_to_the_message_of_the_rule() {
    let message = |config: &str| {
        let source = "uses: a # latest\n";
        let comments = extract(source, Language::Yaml).comments;
        check(source, Language::Yaml, &comments, &settings(config))
            .into_iter()
            .map(|violation| violation.message)
            .collect::<Vec<_>>()
    };
    let allow = "[[rules.trailing-note.allow]]\ncode = '^uses:'\ntext = '^v'\n";
    assert_eq!(
        message(allow),
        ["the comment on this line does not match the allowed form"]
    );
    assert_eq!(
        message(&format!(
            "[rules.trailing-note]\nmessage = 'no note'\n{allow}"
        )),
        ["no note"]
    );
}

#[test]
fn forbidden_patterns_apply_to_every_comment_but_skip_exceptions() {
    assert_eq!(
        found("a = 1\n# 旧設定から消さないこと。\nb = 2\n", Language::Hcl),
        [(2, "forbidden-pattern")]
    );
    assert_eq!(
        found("a = 1\n# 復旧手順を消さないこと。\nb = 2\n", Language::Hcl),
        []
    );
    assert_eq!(
        found(
            "a = 1\n# 復旧手順の旧構成を消さないこと。\nb = 2\n",
            Language::Hcl
        ),
        [(2, "forbidden-pattern")]
    );
    assert_eq!(
        found(
            "a = 1\n# trivy:ignore:AVD-AWS-0089 従来どおり\nb = 2\n",
            Language::Hcl
        ),
        [(2, "forbidden-pattern")]
    );
}

#[test]
fn violations_come_in_line_order() {
    assert_eq!(
        found("a = 1\n# 説明\n# 旧構成\nb = c # x\n", Language::Hcl),
        [
            (2, "required-pattern"),
            (3, "forbidden-pattern"),
            (4, "trailing-note")
        ]
    );
}

#[test]
fn block_comments_are_reported() {
    assert_eq!(
        found("a();\n/* x しないこと。 */\nb();\n", Language::TypeScript),
        [(2, "block-comment")]
    );
    assert_eq!(
        found("a = 1\n/** x */\nb = 2\n", Language::Hcl),
        [(2, "block-comment")]
    );
    assert_eq!(
        found("f(/* x */ 1);\n", Language::JavaScript),
        [(1, "block-comment")]
    );
}

#[test]
fn tool_comments_pass() {
    let source = "const a = /* @__PURE__ */ f();\nimport(/* webpackChunkName: \"x\" */ './x');\n";
    assert_eq!(found(source, Language::JavaScript), []);
    let source = "/** @jest-environment jsdom */\n\n/** @jsxImportSource preact */\na();\n";
    assert_eq!(found(source, Language::Tsx), []);
    assert_eq!(found("#:schema ./s.json\n\na = 1\n", Language::Toml), []);
}

fn jsx(children: &str) -> String {
    format!("const a = (\n  <p>\n{children}\n  </p>\n);\n")
}

#[test]
fn comments_among_jsx_children_follow_the_rules_for_line_comments() {
    for (children, expected) in [
        ("{/* x */}", vec![]),
        ("{/*\n  1\n  2\n*/}", vec![]),
        ("{/*\n  1\n  2\n  3\n*/}", vec![(3, "max-lines")]),
        ("{/* 1 */}\n{/* 2 */}\n{/* 3 */}", vec![(3, "max-lines")]),
        ("{/* 1 */}\n{/* 2 */} <b />\n{/* 3 */}", vec![]),
        ("<b />{/* x */}", vec![(3, "trailing-note")]),
        ("{/** x */}", vec![(3, "docblock")]),
        ("{b /* x */}", vec![(3, "block-comment")]),
        ("<b c={/* x */ 1} />", vec![(3, "block-comment")]),
    ] {
        for language in [Language::Tsx, Language::JavaScript] {
            assert_eq!(
                found_with("", &jsx(children), language),
                expected,
                "{children}"
            );
        }
    }
    assert_eq!(
        found(&jsx("{/* 説明 */}"), Language::Tsx),
        [(3, "required-pattern")]
    );
    assert_eq!(found(&jsx("{/* x を消さないこと。 */}"), Language::Tsx), []);
}

#[test]
fn docblocks_hold_allowed_tags_only() {
    let ok = "<?php\nfinal class A\n{\n    /**\n     * @param array{\n     *     id: int,\n     *     tags: list<string>,\n     * } $row\n     * @return callable(int): string\n     *\n     * @phpstan-assert !null $row\n     */\n    public function f(array $row): callable {}\n\n    /** {@inheritDoc} */\n    public function g(): void {}\n}\n";
    assert_eq!(found(ok, Language::Php), []);
    assert_eq!(
        found(
            "<?php\n/**\n * 行を返す。\n *\n * @return int\n */\nfunction f() {}\n",
            Language::Php
        ),
        [(2, "docblock")]
    );
    assert_eq!(
        found(
            "<?php\n/** @author someone */\nfunction f() {}\n",
            Language::Php
        ),
        [(2, "docblock")]
    );
    assert_eq!(
        found(
            "<?php\n/**\n * @param array{\n *     id: int,\n * } $row\n * 説明\n */\nfunction f() {}\n",
            Language::Php
        ),
        [(2, "docblock")]
    );
    let jsdoc = "/**\n * @param {{\n *   cb: (x: number) => void,\n * }} options\n * @returns {Promise<void>}\n */\nexport function f(options) {}\nconst x = /** @type {Foo} */ (y);\n";
    assert_eq!(found(jsdoc, Language::JavaScript), []);
    assert_eq!(
        found(
            "/** @phpstan-ignore-next-line */\nf();\n",
            Language::TypeScript
        ),
        []
    );
}

#[test]
fn docblock_tags_can_be_replaced() {
    let config = "[rules.docblock]\ntags = ['author', 'x-*']\n";
    assert_eq!(
        found_with(
            config,
            "<?php\n/**\n * @author a\n * @x-y z\n */\nf();\n",
            Language::Php
        ),
        []
    );
    assert_eq!(
        found_with(config, "<?php\n/** @param int $a */\nf();\n", Language::Php),
        [(2, "docblock")]
    );
}

#[test]
fn defaults_leave_pattern_rules_off() {
    assert_eq!(
        found_with("", "a = 1\n# 説明\n# 旧構成\nb = 2\n", Language::Toml),
        []
    );
    assert_eq!(
        found_with(
            "",
            "# header\n\na = 1\n# 1\n# 2\n# 3\nb = 2 # note\n",
            Language::Toml
        ),
        [(1, "file-header"), (4, "max-lines")]
    );
}

#[test]
fn rules_can_be_disabled_and_messages_replaced() {
    let config = "[rules.file-header]\nenabled = false\n[rules.block-comment]\nmessage = 'no blocks'\n[rules.max-lines]\nmax = 1\n";
    let source = "// header\n\n/* b */\n// 1\n// 2\na();\n";
    let extraction = extract(source, Language::TypeScript);
    let violations = check(
        source,
        Language::TypeScript,
        &extraction.comments,
        &settings(config),
    );
    let found: Vec<(usize, &str, &str)> = violations
        .iter()
        .map(|v| (v.line, v.rule, v.message.as_str()))
        .collect();
    assert_eq!(
        found,
        [
            (3, "block-comment", "no blocks"),
            (4, "max-lines", "comments are limited to 1 lines")
        ]
    );
}

#[test]
fn code_on_the_first_line_ends_the_header() {
    let source = "a();\n\n// note\n\nb();\n";
    assert_eq!(found_with("", source, Language::JavaScript), []);
    let source = "#!/usr/bin/env node\n\n// note\n\nb();\n";
    assert_eq!(
        found_with("", source, Language::JavaScript),
        [(3, "file-header")]
    );
}

#[test]
fn code_after_a_comment_ends_the_header() {
    for first in ["/* eslint-disable */ a();", "/* eslint-disable\n*/ a();"] {
        let source = format!("{first}\n\n// note\n\nb();\n");
        assert_eq!(found_with("", &source, Language::JavaScript), []);
        assert_eq!(
            found_with("", &source.replace('\n', "\r\n"), Language::JavaScript),
            []
        );
    }
    let source = "/* eslint-disable */\n\n// note\n\nb();\n";
    assert_eq!(
        found_with("", source, Language::JavaScript),
        [(3, "file-header")]
    );
    let source = "/* eslint-disable */ /* b */\n\n// note\n\nb();\n";
    assert_eq!(
        found_with("", source, Language::JavaScript),
        [(1, "block-comment"), (3, "file-header")]
    );
}

#[test]
fn a_bare_at_sign_is_a_description() {
    let source = "<?php\n/**\n * @ int\n */\nfunction f() {}\n";
    let comments = extract(source, Language::Php).comments;
    let messages: Vec<String> = check(source, Language::Php, &comments, &settings(""))
        .into_iter()
        .map(|violation| violation.message)
        .collect();
    assert_eq!(messages, ["docblocks may hold tags only, not descriptions"]);
}

#[test]
fn pattern_rules_can_be_disabled_with_their_patterns_set() {
    let config = "[rules.required-pattern]\nenabled = false\npattern = 'x'\n[rules.forbidden-pattern]\nenabled = false\npatterns = ['note']\n";
    assert_eq!(
        found_with(config, "a = 1\n# note\nb = 2\n", Language::Toml),
        []
    );
    let config = "[rules.forbidden-pattern]\npatterns = []\nexcept = ['(']\n";
    assert_eq!(
        found_with(config, "a = 1\n# note\nb = 2\n", Language::Toml),
        []
    );
}

#[test]
fn a_forbidden_pattern_can_have_its_own_message_and_exceptions() {
    let config = r#"
[rules.forbidden-pattern]
message = "shared"
patterns = [
  'old',
  { pattern = 'TODO', except = ['TODO\(#\d+\)'], message = "link the TODO" },
  { pattern = '#\d+', message = "no bare numbers" },
  { pattern = 'new' },
]
except = ['renewal', 'TODO list']
"#;
    let message = |config: &str, comment: &str| -> Option<String> {
        let source = format!("a = 1\n# {comment}\nb = 2\n");
        let comments = extract(&source, Language::Toml).comments;
        let found = check(&source, Language::Toml, &comments, &settings(config));
        assert!(found.len() <= 1, "{found:?}");
        found.into_iter().next().map(|violation| violation.message)
    };
    for (comment, expected) in [
        ("old", Some("shared")),
        ("new", Some("shared")),
        ("TODO fix", Some("link the TODO")),
        ("old TODO #2", Some("shared")),
        ("TODO #2", Some("link the TODO")),
        ("TODO(#1) fix", Some("no bare numbers")),
        ("TODO(1) fix", Some("link the TODO")),
        ("TODO list", None),
        ("renewal", None),
        ("plain", None),
    ] {
        assert_eq!(message(config, comment).as_deref(), expected, "{comment}");
    }

    let config = "[rules.forbidden-pattern]\npatterns = [{ pattern = 'new' }]\n";
    assert_eq!(
        message(config, "new").as_deref(),
        Some("comment matches the forbidden pattern `new`")
    );
}

#[test]
fn a_forbidden_pattern_is_a_regex_or_a_table_with_known_keys() {
    for (patterns, expected) in [
        (
            "[1]",
            "expected a regex, or a table with pattern, message and except",
        ),
        (
            "[{ pattern = 'a', mesage = 'x' }]",
            "unknown field `mesage`",
        ),
        ("[{ message = 'x' }]", "missing field `pattern`"),
    ] {
        let config = format!("[rules.forbidden-pattern]\npatterns = {patterns}\n");
        let error = Config::parse(&config).unwrap_err().to_string();
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn docblock_tags_must_be_names_a_tag_can_have() {
    for tag in ["@param", "", "a b", "*param", "phpstan-**", "é"] {
        let config = format!("[rules.docblock]\ntags = ['param', '{tag}']\n");
        let error = Config::parse(&config).unwrap().compile().unwrap_err();
        let expected = format!("rules.docblock.tags: `{tag}` is not a tag name: ");
        assert!(error.to_string().starts_with(&expected), "{error}");
    }
    let config = "[rules.docblock]\ntags = ['*', 'x-*', 'A_b-1']\n";
    assert_eq!(
        found_with(
            config,
            "<?php\n/**\n * @anything\n * @x-y\n * @A_b-1\n */\nfunction f() {}\n",
            Language::Php
        ),
        []
    );
    let config = "[rules.docblock]\nenabled = false\ntags = ['@param']\n";
    assert!(Config::parse(config).unwrap().compile().is_ok());
}

#[test]
fn directives_in_a_docblock_pass_in_any_order() {
    let passes = |text: &str| {
        let source = format!("<?php\n/**\n{text}\n */\nfunction f() {{}}\n");
        found_with("", &source, Language::Php).is_empty()
    };
    for text in [
        " * @param int $a\n * @codeCoverageIgnore",
        " * @codeCoverageIgnore\n * @param int $a",
        " * @return int\n * @noinspection PhpUnused",
    ] {
        assert!(passes(text), "{text}");
    }
    for text in [
        " * @param int $a\n * @codeCoverageIgnore\n * prose",
        " * prose\n * @codeCoverageIgnore",
        " * @codeCoverageIgnore\n * prose",
        " * @codeCoverageIgnore\n *\n *   prose",
    ] {
        assert!(!passes(text), "{text}");
    }
}

#[test]
fn docblock_directives_without_a_tag_cover_the_whole_comment() {
    let config = "[directives]\nextra = ['^Copyright ']\n";
    let source = "<?php\n/**\n * Copyright 2026 A\n * All rights reserved.\n */\nf();\n";
    assert_eq!(found_with(config, source, Language::Php), []);
    let source = "/// noqa\nfn f() {}\n";
    assert_eq!(found_with("", source, Language::Rust), []);
}

#[test]
fn a_tag_takes_the_lines_indented_further() {
    let php = |text: &str| {
        let source = format!("<?php\n/**{text}\n */\nfunction f() {{}}\n");
        found_with("", &source, Language::Php)
    };
    for text in [
        "\n * @param int $a the price\n *     in cents,\n *   rounded",
        "\n * @param int $a the price\n *     (in\n * cents)\n *     rounded",
        "\n * @param array{\n *\n * a: int,\n * } $a\n * @return int",
        "\n   @param int $a the price\n     in cents",
        " @param int $a the price\n *     in cents",
        "\n * @return int\n *     @throws A",
        "\n * @param array<\n * int\n * > $a",
        "\n * @param array{\n * a: (x) => b,\n * } $a",
        "\n * @param array{\n * a: x->b,\n * } $a",
    ] {
        assert_eq!(php(text), [], "{text}");
    }
    for text in [
        "\n * @param int $a the price\n * in cents",
        "\n *   @param int $a the price\n * in cents",
        "\n * @param int $a the price\n *\n *     in cents",
        "\n * @param int $a the price\n *     in cents\n * rounded",
        "\n * @param int $a when a < b\n * prose",
        "\n * @return int :(\n *\n * prose",
        "\n * @param int $a when a < b\n * @author a > b",
        "\n * @return int\n *     @author a",
    ] {
        assert_eq!(php(text), [(2, "docblock")], "{text}");
    }
    assert_eq!(
        found_with(
            "[rules.docblock]\nno-description = ['param']\n",
            "/**\n * @param a\n *   the price\n */\nf();\n",
            Language::JavaScript
        ),
        [(1, "docblock")]
    );
}

#[test]
fn described_tags_are_reported_for_no_description() {
    let config = "[rules.docblock]\nno-description = ['param', 'return', 'returns', 'var', 'type', 'throws', 'psalm-param']\n";
    let php = |tag: &str| format!("<?php\n/**\n * {tag}\n */\nfunction f() {{}}\n");
    let js = |tag: &str| format!("/**\n * {tag}\n */\nfunction f() {{}}\n");
    for tag in [
        "@param int $a",
        "@param $a",
        "@param int ...$a",
        "@param int &$a",
        "@param A & B $a",
        "@param A &B $a",
        "@param int | string $a",
        "@param int |string $a",
        "@param int| string $a",
        "@param array<string, int> $a",
        "@param array{\n *     a: int,\n * } $a",
        "@param callable(int, int): string $a",
        "@param (callable(int): string)|null $a",
        "@return",
        "@return $this",
        "@return ($a is int ? string : null)",
        "@var int",
        "@throws A|B",
        "@psalm-param non-empty-string $a",
        "@phpstan-param int $a described",
        "@deprecated use g instead",
        "@template T of Foo",
    ] {
        assert_eq!(found_with(config, &php(tag), Language::Php), [], "{tag}");
    }
    for tag in [
        "@param int $a described",
        "@param $a described",
        "@param int described",
        "@param array{\n *     a: int,\n * } $a described",
        "@param int $a when a < b",
        "@return int described",
        "@var int $a described",
        "@throws A when it fails",
        "@psalm-param int $a described",
    ] {
        let found = found_with(config, &php(tag), Language::Php);
        assert_eq!(found, [(2, "docblock")], "{tag}");
    }
    for tag in [
        "@param a",
        "@param {string} a",
        "@param {{ b: string }} [a = 1]",
        "@returns {Promise<void>}",
        "@type {{\n *   b: string,\n * }}",
    ] {
        let found = found_with(config, &js(tag), Language::JavaScript);
        assert_eq!(found, [], "{tag}");
    }
    for tag in [
        "@param a described",
        "@param {string} a - described",
        "@returns described",
        "@returns {string} described",
        "@type {string} described",
    ] {
        let found = found_with(config, &js(tag), Language::TypeScript);
        assert_eq!(found, [(1, "docblock")], "{tag}");
    }
}

#[test]
fn no_description_takes_tags_with_a_type_only() {
    let compile = |tag: &str| {
        let config = format!("[rules.docblock]\nno-description = ['param', '{tag}']\n");
        Config::parse(&config).unwrap().compile()
    };
    for tag in ["type", "param-out", "property-read", "phpstan-return"] {
        assert!(compile(tag).is_ok(), "{tag}");
    }
    for tag in ["deprecated", "psalm-type", "x-param", "@param", "param*"] {
        let expected = format!("rules.docblock.no-description: `{tag}` is not a tag with a type");
        let error = compile(tag).unwrap_err().to_string();
        assert!(error.starts_with(&expected), "{error}");
    }
}

#[test]
fn config_errors_name_the_field() {
    for (config, field) in [
        ("exclude = ['a/**/[']", "exclude: "),
        ("[directives]\nextra = ['(']", "directives.extra: "),
        (
            "[[overrides]]\nfiles = ['a/**/[']\ndisable = []",
            "overrides.files: ",
        ),
        (
            "[rules.forbidden-pattern]\npatterns = ['(']",
            "rules.forbidden-pattern.patterns: ",
        ),
        (
            "[rules.forbidden-pattern]\npatterns = [{ pattern = '(' }]",
            "rules.forbidden-pattern.patterns: ",
        ),
        (
            "[rules.forbidden-pattern]\npatterns = [{ pattern = 'a', except = ['('] }]",
            "rules.forbidden-pattern.patterns.except: ",
        ),
        (
            "[rules.forbidden-pattern]\npatterns = ['a']\nexcept = ['(']",
            "rules.forbidden-pattern.except: ",
        ),
        (
            "[[rules.trailing-note.allow]]\ncode = '('",
            "rules.trailing-note.allow.code: ",
        ),
        (
            "[[rules.trailing-note.allow]]\ncode = 'a'\ntext = '('",
            "rules.trailing-note.allow.text: ",
        ),
    ] {
        let error = Config::parse(config).unwrap().compile().unwrap_err();
        assert!(error.to_string().starts_with(field), "{error}");
    }
}

#[test]
fn config_errors_are_reported() {
    assert!(Config::parse("unknown = 1").is_err());
    assert!(Config::parse("[rules.max-lines]\nmaxx = 1").is_err());
    assert!(
        Config::parse("[rules.required-pattern]\npattern = '('")
            .unwrap()
            .compile()
            .is_err()
    );
    assert!(
        Config::parse("[rules.forbidden-pattern]\npatterns = ['(?<!a)b']")
            .unwrap()
            .compile()
            .is_err()
    );
}

const EVERY_RULE: &str =
    "[rules.required-pattern]\npattern = 'must'\n[rules.forbidden-pattern]\npatterns = ['never']\n";

fn found_at(config: &str, path: &str, source: &str) -> Vec<(usize, &'static str)> {
    let extraction = extract(source, Language::TypeScript);
    let settings = settings(config);
    let settings = settings.for_path(Path::new(path));
    check(
        source,
        Language::TypeScript,
        &extraction.comments,
        &settings,
    )
    .into_iter()
    .map(|violation| (violation.line, violation.rule))
    .collect()
}

#[test]
fn an_override_switches_one_rule_off_for_matching_paths() {
    let cases = [
        ("block-comment", "a();\n/* must */\nb();\n", 2),
        ("docblock", "/** must */\nfunction f() {}\n", 1),
        ("file-header", "// must\n\na();\n", 1),
        ("max-lines", "a();\n// must\n// 2\n// 3\nb();\n", 2),
        ("required-pattern", "a();\n// note\nb();\n", 2),
        ("forbidden-pattern", "a();\n// must never\nb();\n", 2),
        ("trailing-note", "a(); // must\n", 1),
    ];
    assert_eq!(
        cases.map(|(rule, ..)| rule),
        RULES.each_ref().map(|rule| rule.id)
    );
    for (rule, source, line) in cases {
        let config =
            format!("{EVERY_RULE}[[overrides]]\nfiles = ['gen/**']\ndisable = ['{rule}']\n");
        assert_eq!(found_at(&config, "src/a.ts", source), [(line, rule)]);
        assert_eq!(found_at(&config, "gen/a.ts", source), [], "{rule}");
        for (other, source, line) in cases.iter().filter(|(other, ..)| *other != rule) {
            assert_eq!(
                found_at(&config, "gen/a.ts", source),
                [(*line, *other)],
                "{rule}"
            );
        }
    }
}

#[test]
fn a_rule_switched_off_leaves_the_comment_to_the_other_rules() {
    let config = "[[overrides]]\nfiles = ['gen/**']\ndisable = ['file-header']\n";
    let source = "// 1\n// 2\n// 3\n\na();\n";
    assert_eq!(found_at(config, "src/a.ts", source), [(1, "file-header")]);
    assert_eq!(found_at(config, "gen/a.ts", source), [(1, "max-lines")]);
}

#[test]
fn overrides_that_match_a_path_add_up() {
    let config = "[[overrides]]\nfiles = ['gen/**', '**/*.gen.ts']\ndisable = ['block-comment', 'max-lines']\n[[overrides]]\nfiles = ['**/a.ts']\ndisable = ['trailing-note']\n";
    let source = "a(); // note\n/* b */\n// 1\n// 2\n// 3\nb();\n";
    let all = [(1, "trailing-note"), (2, "block-comment"), (3, "max-lines")];
    assert_eq!(found_at(config, "src/b.ts", source), all);
    assert_eq!(found_at(config, "gen/b.ts", source), all[..1]);
    assert_eq!(found_at(config, "src/b.gen.ts", source), all[..1]);
    assert_eq!(found_at(config, "src/a.ts", source), all[1..]);
    assert_eq!(found_at(config, "gen/a.ts", source), []);
    let config = "[[overrides]]\nfiles = []\ndisable = ['block-comment']\n[[overrides]]\nfiles = ['**']\ndisable = []\n";
    assert_eq!(found_at(config, "gen/a.ts", source), all);
}

#[test]
fn an_override_needs_files_and_known_rules() {
    for (config, expected) in [
        ("[[overrides]]\nfiles = ['a']\n", "missing field `disable`"),
        ("[[overrides]]\ndisable = []\n", "missing field `files`"),
        (
            "[[overrides]]\nfiles = ['a']\ndisable = ['docblocks']\n",
            "unknown variant `docblocks`, expected one of `block-comment`",
        ),
        (
            "[[overrides]]\nfiles = ['a']\ndisable = []\nenabled = true\n",
            "unknown field `enabled`",
        ),
    ] {
        let error = Config::parse(config).unwrap_err().to_string();
        assert!(error.contains(expected), "{error}");
    }
}

fn is_listed(config: &str, docblock: &str, language: Language) -> bool {
    let source = match language {
        Language::Php => format!("<?php\n{docblock}\nfunction f() {{}}\n"),
        _ => format!("{docblock}\nfunction f() {{}}\n"),
    };
    let comments = extract(&source, language).comments;
    let listed = |all| list(&source, language, &comments, &settings(config), all).len();
    assert_eq!(listed(true), 1, "{docblock}");
    listed(false) == 1
}

#[test]
fn list_leaves_out_docblocks_that_hold_only_types() {
    let php = [
        "@param int $cents",
        "@param array{\n *     id: int,\n * } $row\n * @return list<string>",
        "@return int|null\n *\n * @throws E",
        "@phpstan-return list<int>",
        "@internal",
        "{@inheritDoc}",
        "@param int $a\n * @codeCoverageIgnore",
        "@phpstan-ignore-next-line",
        "@template T",
        "@template T of Model",
        "@phpstan-template-covariant T of array<int, string>",
        "@implements IteratorAggregate<int, string>",
        "@phpstan-assert-if-true !null $this->name",
        "@mixin Builder<User>",
    ];
    for text in php {
        let docblock = format!("/**\n * {text}\n */");
        assert!(!is_listed("", &docblock, Language::Php), "{text}");
    }
    let script = ["@param {number} cents", "@type {string}", "@returns {void}"];
    for text in script {
        let docblock = format!("/** {text} */");
        assert!(!is_listed("", &docblock, Language::JavaScript), "{text}");
    }
    assert!(!is_listed(
        "",
        "/** noinspection PhpUnused */",
        Language::Php
    ));
}

#[test]
fn list_keeps_docblocks_that_say_something() {
    let php = [
        "",
        "Formats prices.",
        "@param int $cents never negative",
        "@param int $a\n * @return int the sum",
        "@return int\n *\n * The sum.",
        "@internal not covered by the promise",
        "@deprecated 8.5",
        "@template T the model",
        "@template T is Model",
        "@template T of Model the owner",
        "@mixin Builder for the IDE",
        "@codeCoverageIgnore\n * Never called.",
        "@author",
    ];
    for text in php {
        let docblock = format!("/**\n * {text}\n */");
        assert!(is_listed("", &docblock, Language::Php), "{text}");
    }
    for text in [
        "@param {number} cents not negative",
        "@template T",
        "@extends Base",
    ] {
        let docblock = format!("/** {text} */");
        assert!(is_listed("", &docblock, Language::JavaScript), "{text}");
    }
}

#[test]
fn list_keeps_a_bare_tag_only_when_the_docblock_rule_reports_it() {
    let docblock = "/** @author */";
    let cases = [
        ("", true),
        ("[rules.docblock]\ntags = [\"author\"]\n", false),
        ("[rules.docblock]\nenabled = false\n", false),
    ];
    for (config, expected) in cases {
        assert_eq!(
            is_listed(config, docblock, Language::Php),
            expected,
            "{config}"
        );
    }
}

#[test]
fn list_keeps_doc_comments_in_rust() {
    let source = "/// @internal\nfn f() {}\n";
    let comments = extract(source, Language::Rust).comments;
    let listed = list(source, Language::Rust, &comments, &settings(""), false);
    assert_eq!(listed, comments);
}
