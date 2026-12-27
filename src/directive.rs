use regex::RegexSet;

use crate::language::Language;

struct Group {
    #[cfg_attr(not(test), expect(dead_code))]
    title: &'static str,
    #[cfg_attr(not(test), expect(dead_code))]
    language: Language,
    tools: &'static [Tool],
}

struct Tool {
    #[cfg_attr(not(test), expect(dead_code))]
    name: &'static str,
    patterns: &'static [&'static str],
    #[cfg_attr(not(test), expect(dead_code))]
    examples: &'static [&'static str],
}

const BUILTIN: &[Group] = &[
    Group {
        title: "GitHub Actions",
        language: Language::Yaml,
        tools: &[
            Tool {
                name: "arbitre, actionlint",
                patterns: &[r"^(arbitre|j?actionlint)\s+ignore="],
                examples: &[
                    "# arbitre ignore=unpinned-uses",
                    "# actionlint ignore=SC2086",
                    "# jactionlint ignore=unpinned-uses",
                ],
            },
            Tool {
                name: "zizmor",
                patterns: &[r"^zizmor:\s*ignore\["],
                examples: &["# zizmor: ignore[artipacked]"],
            },
        ],
    },
    Group {
        title: "Terraform",
        language: Language::Hcl,
        tools: &[
            Tool {
                name: "TFLint",
                patterns: &[r"^tflint-ignore(-file)?:"],
                examples: &[
                    "# tflint-ignore: terraform_unused_declarations",
                    "# tflint-ignore-file: terraform_unused_declarations",
                ],
            },
            Tool {
                name: "Trivy, tfsec",
                patterns: &[r"^(trivy|tfsec):ignore"],
                examples: &[
                    "# trivy:ignore:AVD-AWS-0057",
                    "# tfsec:ignore:aws-s3-enable-versioning",
                ],
            },
            Tool {
                name: "Checkov",
                patterns: &[r"^checkov:skip="],
                examples: &["# checkov:skip=CKV_AWS_20: the bucket is public"],
            },
        ],
    },
    Group {
        title: "Dockerfile",
        language: Language::Dockerfile,
        tools: &[
            Tool {
                name: "BuildKit",
                patterns: &[
                    r"^syntax\s*=\s*[\w.:@-]+/[\w.:/@-]+$",
                    r"^escape\s*=\s*[\\`]$",
                    r"^check\s*=\s*(skip|error)=\S+$",
                ],
                examples: &[
                    "# syntax=docker/dockerfile:1",
                    "# escape=\\",
                    "# check=skip=all",
                    "# check=error=true",
                ],
            },
            Tool {
                name: "hadolint",
                patterns: &[r"^hadolint\s+(global\s+)?(ignore|shell)="],
                examples: &[
                    "# hadolint ignore=DL3018",
                    "# hadolint global ignore=DL3018",
                    "# hadolint shell=bash",
                ],
            },
        ],
    },
    Group {
        title: "Shell",
        language: Language::Shell,
        tools: &[Tool {
            name: "ShellCheck",
            patterns: &[
                r"^shellcheck\s+(disable|enable|external-sources|source|source-path|shell)=",
            ],
            examples: &[
                "# shellcheck disable=SC2086",
                "# shellcheck enable=quote-safe-variables",
                "# shellcheck external-sources=true",
                "# shellcheck source=lib.sh",
                "# shellcheck source-path=SCRIPTDIR",
                "# shellcheck shell=bash",
            ],
        }],
    },
    Group {
        title: "YAML and TOML",
        language: Language::Yaml,
        tools: &[
            Tool {
                name: "yamllint",
                patterns: &[r"^yamllint\s+(disable|enable)"],
                examples: &[
                    "# yamllint disable-line rule:line-length",
                    "# yamllint enable",
                ],
            },
            Tool {
                name: "YAML Language Server",
                patterns: &[r"^yaml-language-server:"],
                examples: &["# yaml-language-server: $schema=https://example.com/a.json"],
            },
            Tool {
                name: "Taplo, Tombi",
                patterns: &[r"^:schema\s"],
                examples: &["#:schema https://example.com/a.json"],
            },
        ],
    },
    Group {
        title: "JavaScript and TypeScript",
        language: Language::TypeScript,
        tools: &[
            Tool {
                name: "TypeScript",
                patterns: &[
                    r"^@ts-(expect-error|ignore|nocheck|check)\b",
                    r"^/\s*<(reference|amd-)",
                ],
                examples: &[
                    "// @ts-expect-error",
                    "// @ts-ignore",
                    "// @ts-nocheck",
                    "// @ts-check",
                    "/// <reference types=\"node\" />",
                    "/// <amd-module name=\"a\" />",
                ],
            },
            Tool {
                name: "Biome",
                patterns: &[r"^biome-ignore(-all|-start|-end)?\s"],
                examples: &[
                    "// biome-ignore lint/suspicious/noExplicitAny: boundary",
                    "// biome-ignore-all lint: generated",
                    "// biome-ignore-start lint: generated",
                    "// biome-ignore-end lint: generated",
                ],
            },
            Tool {
                name: "Oxlint",
                patterns: &[r"^oxlint-(disable|enable)"],
                examples: &[
                    "// oxlint-disable-next-line no-console",
                    "// oxlint-enable no-console",
                ],
            },
            Tool {
                name: "ESLint",
                patterns: &[r"^eslint-(disable|enable|env)"],
                examples: &[
                    "// eslint-disable-next-line no-console",
                    "/* eslint-enable no-console */",
                    "/* eslint-env node */",
                ],
            },
            Tool {
                name: "Prettier",
                patterns: &[r"^prettier-ignore\b"],
                examples: &["// prettier-ignore"],
            },
            Tool {
                name: "Istanbul, c8, V8",
                patterns: &[r"^(istanbul|c8|v8)\s+ignore\b"],
                examples: &[
                    "/* istanbul ignore next */",
                    "/* c8 ignore next */",
                    "/* v8 ignore next */",
                ],
            },
            Tool {
                name: "Jest, Vitest",
                patterns: &[r"^@(jest|vitest)-(environment|config)"],
                examples: &[
                    "/** @jest-environment jsdom */",
                    "/** @jest-config {} */",
                    "// @vitest-environment jsdom",
                    "// @vitest-config {}",
                ],
            },
            Tool {
                name: "Bundlers",
                patterns: &[
                    r"^[@#]__(PURE|NO_SIDE_EFFECTS)__",
                    r"^(webpack|turbopack)[A-Z][A-Za-z]*:",
                    r"^@vite-ignore\b",
                ],
                examples: &[
                    "/* @__PURE__ */",
                    "/* #__NO_SIDE_EFFECTS__ */",
                    "/* webpackChunkName: \"a\" */",
                    "/* turbopackIgnore: true */",
                    "/* @vite-ignore */",
                ],
            },
            Tool {
                name: "JSX",
                patterns: &[r"^@jsx(Runtime|ImportSource|Frag)?\s"],
                examples: &[
                    "/** @jsx h */",
                    "/** @jsxRuntime classic */",
                    "/** @jsxImportSource preact */",
                    "/** @jsxFrag Fragment */",
                ],
            },
        ],
    },
    Group {
        title: "PHP",
        language: Language::Php,
        tools: &[
            Tool {
                name: "PHPStan",
                patterns: &[r"^@phpstan-ignore"],
                examples: &["// @phpstan-ignore variable.undefined"],
            },
            Tool {
                name: "Psalm, Phan",
                patterns: &[r"^@(psalm|phan)-suppress\b"],
                examples: &[
                    "/** @psalm-suppress MixedAssignment */",
                    "/** @phan-suppress PhanTypeMismatchReturn */",
                ],
            },
            Tool {
                name: "Mago",
                patterns: &[r"^@mago-(ignore|expect)\b"],
                examples: &[
                    "// @mago-ignore lint:no-empty",
                    "// @mago-expect lint:no-empty",
                ],
            },
            Tool {
                name: "PHP_CodeSniffer",
                patterns: &[r"^phpcs:(ignore|disable|enable)"],
                examples: &["// phpcs:ignore", "// phpcs:disable", "// phpcs:enable"],
            },
            Tool {
                name: "PHPUnit",
                patterns: &[r"^@codeCoverageIgnore"],
                examples: &[
                    "// @codeCoverageIgnoreStart",
                    "// @codeCoverageIgnoreEnd",
                    "/** @codeCoverageIgnore */",
                ],
            },
        ],
    },
    Group {
        title: "Python",
        language: Language::Python,
        tools: &[
            Tool {
                name: "Ruff, Flake8",
                patterns: &[
                    r"(?i)^((ruff|flake8)\s*:\s*)?noqa\b",
                    r"^ruff\s*:\s*(ignore|file-ignore|disable|enable)\[",
                ],
                examples: &[
                    "# noqa: F401",
                    "# ruff: noqa",
                    "# flake8: noqa",
                    "# ruff: ignore[F401]",
                    "# ruff: file-ignore[F401]",
                    "# ruff: disable[F401]",
                    "# ruff: enable[F401]",
                ],
            },
            Tool {
                name: "isort",
                patterns: &[r"^(ruff\s*:\s*)?isort\s*:\s*(skip_file|skip|on|off|split)\b"],
                examples: &[
                    "# isort: skip",
                    "# isort: skip_file",
                    "# isort: on",
                    "# isort: off",
                    "# isort: split",
                ],
            },
            Tool {
                name: "Black, YAPF",
                patterns: &[
                    r"^fmt\s*:\s*(on|off|skip)\s*(#|$)",
                    r"^yapf\s*:\s*(disable|enable)\b",
                ],
                examples: &[
                    "# fmt: on",
                    "# fmt: off",
                    "# fmt: skip",
                    "# yapf: disable",
                    "# yapf: enable",
                ],
            },
            Tool {
                name: "Type checkers",
                patterns: &[
                    r"^type\s*:\s*ignore\s*(\[|#|$)",
                    r"^(ty|pyright|pyrefly)\s*:\s*ignore(\s|\[|$)",
                    r"^pyright\s*:\s*(basic|standard|strict|report\w+\s*=)",
                    r"^mypy\s*:\s*[a-z]+([-_][a-z]+)+\s*(=|,|$)",
                ],
                examples: &[
                    "# type: ignore[arg-type]",
                    "# ty: ignore",
                    "# pyright: ignore",
                    "# pyrefly: ignore",
                    "# pyright: strict",
                    "# mypy: disable-error-code=attr-defined",
                ],
            },
            Tool {
                name: "Pylint",
                patterns: &[r"^pylint\s*:\s*((disable|enable|disable-next)\s*=|skip-file)"],
                examples: &[
                    "# pylint: disable=no-member",
                    "# pylint: enable=no-member",
                    "# pylint: disable-next=no-member",
                    "# pylint: skip-file",
                ],
            },
            Tool {
                name: "coverage.py",
                patterns: &[r"(?i)^pragma\s*:?\s*no\s*(cover|branch)\b"],
                examples: &["# pragma: no cover", "# pragma: no branch"],
            },
            Tool {
                name: "Bandit",
                patterns: &[r"^nosec\b"],
                examples: &["# nosec B602"],
            },
            Tool {
                name: "Encoding",
                patterns: &[r"^-\*-.*-\*-$", r"^coding[:=]\s*[-\w.]+$"],
                examples: &["# -*- coding: utf-8 -*-", "# coding: utf-8"],
            },
            Tool {
                name: "Inline script metadata",
                patterns: &[r"^/// [a-zA-Z0-9-]+\n(?s:.*)\n///$"],
                examples: &["# /// script\n# dependencies = []\n# ///"],
            },
        ],
    },
    Group {
        title: "Any language",
        language: Language::TypeScript,
        tools: &[
            Tool {
                name: "Renovate",
                patterns: &[r"^renovate:"],
                examples: &["// renovate: datasource=npm depName=vite"],
            },
            Tool {
                name: "JetBrains IDEs",
                patterns: &[r"^@?noinspection\b"],
                examples: &["// noinspection JSUnusedGlobalSymbols"],
            },
        ],
    },
];

fn patterns<'a>() -> impl Iterator<Item = &'a str> {
    BUILTIN
        .iter()
        .flat_map(|group| group.tools)
        .flat_map(|tool| tool.patterns)
        .copied()
}

#[derive(Debug, Clone)]
pub struct Directives(RegexSet);

impl Directives {
    pub fn new(extra: &[String]) -> Result<Self, regex::Error> {
        RegexSet::new(patterns().chain(extra.iter().map(String::as_str))).map(Self)
    }

    pub fn is_match(&self, text: &str) -> bool {
        self.0.is_match(text)
    }
}

#[cfg(test)]
mod tests {
    use std::{env, fs};

    use regex::Regex;

    use super::{BUILTIN, Directives};
    use crate::extract::extract;
    use crate::language::Language;

    fn is_directive(text: &str) -> bool {
        Directives::new(&[]).unwrap().is_match(text)
    }

    #[test]
    fn adds_configured_patterns() {
        let directives = Directives::new(&[r"^mytool:".to_string()]).unwrap();
        assert!(directives.is_match("mytool: skip"));
        assert!(directives.is_match("renovate: datasource=npm"));
        assert!(!directives.is_match("about mytool: skip"));
    }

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
                    assert!(is_directive(text), "{text}");
                }
                for pattern in tool.patterns {
                    let regex = Regex::new(pattern).unwrap();
                    assert!(texts.iter().any(|text| regex.is_match(text)), "{pattern}");
                }
            }
        }
    }

    #[test]
    fn recognizes_tool_directives() {
        for text in [
            "tflint-ignore: terraform_unused_declarations",
            "trivy:ignore:AVD-AWS-0057",
            "arbitre ignore=unpinned-uses",
            "actionlint ignore=SC2086",
            "jactionlint ignore=secrets-outside-env",
            "shellcheck disable=SC2086",
            "shellcheck source-path=SCRIPTDIR",
            "shellcheck external-sources=true",
            "hadolint ignore=DL3008,DL3009",
            "hadolint global ignore=DL3003",
            "hadolint shell=bash",
            "syntax=docker/dockerfile:1",
            "syntax = docker.io/docker/dockerfile:1.7-labs",
            "escape=`",
            "escape = \\",
            "check=skip=JSONArgsRecommended,StageNameCasing",
            "check=skip=all;error=true",
            "check = error=true",
            "renovate: datasource=github-releases depName=foo/bar",
            "@ts-expect-error upstream types are wrong",
            "/ <reference types=\"node\" />",
            "biome-ignore lint/suspicious/noExplicitAny: boundary",
            "oxlint-disable",
            "oxlint-disable-next-line no-console",
            "oxlint-disable-line no-console, no-plusplus",
            "oxlint-enable no-console",
            "@mago-ignore lint:no-empty",
            "@mago-expect lint:no-empty-catch-clause -- may time out",
            "zizmor: ignore[artipacked,ref-confusion]",
            "zizmor: ignore[template-injection] the input is fixed",
            "eslint-disable-next-line no-console",
            "@phpstan-ignore-next-line",
            "phpcs:ignore Generic.Files.LineLength",
            "noinspection PhpUnused",
            "@__PURE__",
            "#__PURE__",
            "#__NO_SIDE_EFFECTS__",
            "webpackChunkName: \"x\"",
            "webpackPrefetch: true, webpackChunkName: \"x\"",
            "turbopackIgnore: true",
            "@vite-ignore",
            "@jest-environment jsdom",
            "@jest-config-loader ts-node",
            "@vitest-environment happy-dom",
            "@jsx h",
            "@jsxFrag Fragment",
            "@jsxRuntime automatic",
            "@jsxImportSource preact",
            ":schema ./schema.json",
            "noqa",
            "NOQA:E501",
            "noqa: F401, E741",
            "ruff: noqa: F841",
            "flake8: noqa",
            "ruff: ignore[E501]",
            "ruff: file-ignore[F401, ARG001]",
            "ruff: disable[E741]",
            "ruff: enable[E741]",
            "isort: skip_file",
            "isort:skip",
            "ruff: isort: split",
            "fmt: off",
            "fmt: skip",
            "yapf: disable",
            "type: ignore",
            "type: ignore[arg-type] # reason",
            "ty: ignore[invalid-argument-type]",
            "pyright: ignore[reportPrivateUsage]",
            "pyrefly: ignore",
            "pyright: strict, reportUnusedImport=false",
            "pyright: reportUnusedImport=false",
            "mypy: disallow-untyped-defs",
            "mypy: disable-error-code=\"attr-defined\"",
            "pylint: disable=invalid-name",
            "pylint: disable-next=invalid-name",
            "pylint: skip-file",
            "pragma: no cover",
            "pragma: NO COVER",
            "pragma: no branch",
            "nosec B404",
            "-*- coding: utf-8 -*-",
            "coding: utf-8",
            "coding=latin-1",
            "/// script\ndependencies = []\n///",
        ] {
            assert!(is_directive(text), "{text}");
        }
    }

    #[test]
    fn leaves_prose_alone() {
        for text in [
            "renovate が更新する",
            "ここで ignore しないこと",
            "90 days",
            "eslint の設定",
            "oxlint の設定",
            "@mago-style の設定",
            "zizmor: 設定を変えないこと",
            "global options",
            "hadolint の設定",
            "syntax = \"proto3\"",
            "syntax=bash",
            "escape=true",
            "escape the quotes",
            "check=false",
            "check = skip the cache",
            "SPDX-License-Identifier: MIT",
            "webpack: 設定を変えないこと",
            "@jsxed で変換する",
            "schema ./schema.json",
            "the noqa above is required",
            "ruff の設定",
            "ruff: 設定を変えないこと",
            "isort: 順番を変えないこと",
            "fmt: 出力の形",
            "type: ignored by the server",
            "type: int",
            "type: ignore when it is null",
            "fmt: on by default",
            "pyright: 設定を変えないこと",
            "mypy: 型が合わない",
            "mypy: broken on 3.9",
            "pylint: 設定を変えないこと",
            "pragma: once",
            "no cover",
            "nosecret",
            "-*- draft",
            "coding: the hard way",
            "/// script",
            "/// a note\nabout\n///",
        ] {
            assert!(!is_directive(text), "{text}");
        }
    }
}
