use regex::RegexSet;

#[cfg(test)]
use crate::language::Language;

pub(crate) struct Group {
    #[cfg(test)]
    pub(crate) title: &'static str,
    #[cfg(test)]
    pub(crate) language: Language,
    pub(crate) tools: &'static [Tool],
}

pub(crate) struct Tool {
    #[cfg(test)]
    pub(crate) name: &'static str,
    pub(crate) patterns: &'static [&'static str],
    #[cfg(test)]
    pub(crate) examples: &'static [&'static str],
}

macro_rules! group {
    ($title:expr, $language:expr, $tools:expr $(,)?) => {
        Group {
            #[cfg(test)]
            title: $title,
            #[cfg(test)]
            language: $language,
            tools: $tools,
        }
    };
}

macro_rules! tool {
    ($name:expr, $patterns:expr, $examples:expr $(,)?) => {
        Tool {
            #[cfg(test)]
            name: $name,
            patterns: $patterns,
            #[cfg(test)]
            examples: $examples,
        }
    };
}

pub(crate) const BUILTIN: &[Group] = &[
    group!(
        "GitHub Actions",
        Language::Yaml,
        &[
            tool!(
                "arbitre, actionlint",
                &[r"^(arbitre|j?actionlint)\s+ignore="],
                &[
                    "# arbitre ignore=unpinned-uses",
                    "# actionlint ignore=SC2086",
                    "# jactionlint ignore=unpinned-uses",
                ],
            ),
            tool!(
                "zizmor",
                &[r"^zizmor:\s*ignore\["],
                &["# zizmor: ignore[artipacked]"],
            ),
        ],
    ),
    group!(
        "Terraform",
        Language::Hcl,
        &[
            tool!(
                "TFLint",
                &[r"^tflint-ignore(-file)?:"],
                &[
                    "# tflint-ignore: terraform_unused_declarations",
                    "# tflint-ignore-file: terraform_unused_declarations",
                ],
            ),
            tool!(
                "Trivy, tfsec",
                &[r"^(trivy|tfsec):ignore"],
                &[
                    "# trivy:ignore:AVD-AWS-0057",
                    "# tfsec:ignore:aws-s3-enable-versioning",
                ],
            ),
            tool!(
                "Checkov",
                &[r"^checkov:skip="],
                &["# checkov:skip=CKV_AWS_20: the bucket is public"],
            ),
        ],
    ),
    group!(
        "Dockerfile",
        Language::Dockerfile,
        &[
            tool!(
                "BuildKit",
                &[
                    r"^syntax\s*=\s*[\w.:@-]+/[\w.:/@-]+$",
                    r"^escape\s*=\s*[\\`]$",
                    r"^check\s*=\s*(skip|error)=\S+$",
                ],
                &[
                    "# syntax=docker/dockerfile:1",
                    "# escape=\\",
                    "# check=skip=all",
                    "# check=error=true",
                ],
            ),
            tool!(
                "hadolint",
                &[r"^hadolint\s+(global\s+)?(ignore|shell)="],
                &[
                    "# hadolint ignore=DL3018",
                    "# hadolint global ignore=DL3018",
                    "# hadolint shell=bash",
                ],
            ),
        ],
    ),
    group!(
        "Shell",
        Language::Shell,
        &[tool!(
            "ShellCheck",
            &[r"^shellcheck\s+(disable|enable|external-sources|source|source-path|shell)=",],
            &[
                "# shellcheck disable=SC2086",
                "# shellcheck enable=quote-safe-variables",
                "# shellcheck external-sources=true",
                "# shellcheck source=lib.sh",
                "# shellcheck source-path=SCRIPTDIR",
                "# shellcheck shell=bash",
            ],
        )],
    ),
    group!(
        "YAML and TOML",
        Language::Yaml,
        &[
            tool!(
                "yamllint",
                &[r"^yamllint\s+(disable|enable)"],
                &[
                    "# yamllint disable-line rule:line-length",
                    "# yamllint enable",
                ],
            ),
            tool!(
                "YAML Language Server",
                &[r"^yaml-language-server:"],
                &["# yaml-language-server: $schema=https://example.com/a.json"],
            ),
            tool!(
                "Taplo, Tombi",
                &[r"^:schema\s"],
                &["#:schema https://example.com/a.json"],
            ),
        ],
    ),
    group!(
        "JavaScript and TypeScript",
        Language::TypeScript,
        &[
            tool!(
                "TypeScript",
                &[
                    r"^@ts-(expect-error|ignore|nocheck|check)\b",
                    r"^/\s*<(reference|amd-)",
                ],
                &[
                    "// @ts-expect-error",
                    "// @ts-ignore",
                    "// @ts-nocheck",
                    "// @ts-check",
                    "/// <reference types=\"node\" />",
                    "/// <amd-module name=\"a\" />",
                ],
            ),
            tool!(
                "Biome",
                &[r"^biome-ignore(-all|-start|-end)?\s"],
                &[
                    "// biome-ignore lint/suspicious/noExplicitAny: boundary",
                    "// biome-ignore-all lint: generated",
                    "// biome-ignore-start lint: generated",
                    "// biome-ignore-end lint: generated",
                ],
            ),
            tool!(
                "Oxlint",
                &[r"^oxlint-(disable|enable)"],
                &[
                    "// oxlint-disable-next-line no-console",
                    "// oxlint-enable no-console",
                ],
            ),
            tool!(
                "ESLint",
                &[r"^eslint-(disable|enable|env)"],
                &[
                    "// eslint-disable-next-line no-console",
                    "/* eslint-enable no-console */",
                    "/* eslint-env node */",
                ],
            ),
            tool!(
                "Prettier",
                &[r"^prettier-ignore\b"],
                &["// prettier-ignore"],
            ),
            tool!(
                "Istanbul, c8, V8",
                &[r"^(istanbul|c8|v8)\s+ignore\b"],
                &[
                    "/* istanbul ignore next */",
                    "/* c8 ignore next */",
                    "/* v8 ignore next */",
                ],
            ),
            tool!(
                "Jest, Vitest",
                &[r"^@(jest|vitest)-(environment|config)"],
                &[
                    "/** @jest-environment jsdom */",
                    "/** @jest-config {} */",
                    "// @vitest-environment jsdom",
                    "// @vitest-config {}",
                ],
            ),
            tool!(
                "Bundlers",
                &[
                    r"^[@#]__(PURE|NO_SIDE_EFFECTS)__",
                    r"^(webpack|turbopack)[A-Z][A-Za-z]*:",
                    r"^@vite-ignore\b",
                ],
                &[
                    "/* @__PURE__ */",
                    "/* #__NO_SIDE_EFFECTS__ */",
                    "/* webpackChunkName: \"a\" */",
                    "/* turbopackIgnore: true */",
                    "/* @vite-ignore */",
                ],
            ),
            tool!(
                "JSX",
                &[r"^@jsx(Runtime|ImportSource|Frag)?\s"],
                &[
                    "/** @jsx h */",
                    "/** @jsxRuntime classic */",
                    "/** @jsxImportSource preact */",
                    "/** @jsxFrag Fragment */",
                ],
            ),
        ],
    ),
    group!(
        "PHP",
        Language::Php,
        &[
            tool!(
                "PHPStan",
                &[r"^@phpstan-ignore"],
                &["// @phpstan-ignore variable.undefined"],
            ),
            tool!(
                "Psalm, Phan",
                &[r"^@(psalm|phan)-suppress\b"],
                &[
                    "/** @psalm-suppress MixedAssignment */",
                    "/** @phan-suppress PhanTypeMismatchReturn */",
                ],
            ),
            tool!(
                "Mago",
                &[r"^@mago-(ignore|expect)\b"],
                &[
                    "// @mago-ignore lint:no-empty",
                    "// @mago-expect lint:no-empty",
                ],
            ),
            tool!(
                "PHP_CodeSniffer",
                &[r"^phpcs:(ignore|disable|enable)"],
                &["// phpcs:ignore", "// phpcs:disable", "// phpcs:enable"],
            ),
            tool!(
                "PHPUnit",
                &[r"^@codeCoverageIgnore"],
                &[
                    "// @codeCoverageIgnoreStart",
                    "// @codeCoverageIgnoreEnd",
                    "/** @codeCoverageIgnore */",
                ],
            ),
        ],
    ),
    group!(
        "Python",
        Language::Python,
        &[
            tool!(
                "Ruff, Flake8",
                &[
                    r"(?i)^((ruff|flake8)\s*:\s*)?noqa\b",
                    r"^ruff\s*:\s*(ignore|file-ignore|disable|enable)\[",
                ],
                &[
                    "# noqa: F401",
                    "# ruff: noqa",
                    "# flake8: noqa",
                    "# ruff: ignore[F401]",
                    "# ruff: file-ignore[F401]",
                    "# ruff: disable[F401]",
                    "# ruff: enable[F401]",
                ],
            ),
            tool!(
                "isort",
                &[r"^(ruff\s*:\s*)?isort\s*:\s*(skip_file|skip|on|off|split)\b"],
                &[
                    "# isort: skip",
                    "# isort: skip_file",
                    "# isort: on",
                    "# isort: off",
                    "# isort: split",
                ],
            ),
            tool!(
                "Black, YAPF",
                &[
                    r"^fmt\s*:\s*(on|off|skip)\s*(#|$)",
                    r"^yapf\s*:\s*(disable|enable)\b",
                ],
                &[
                    "# fmt: on",
                    "# fmt: off",
                    "# fmt: skip",
                    "# yapf: disable",
                    "# yapf: enable",
                ],
            ),
            tool!(
                "Type checkers",
                &[
                    r"^type\s*:\s*ignore\s*(\[|#|$)",
                    r"^(ty|pyright|pyrefly)\s*:\s*ignore(\s|\[|$)",
                    r"^pyright\s*:\s*(basic|standard|strict|report\w+\s*=)",
                    r"^mypy\s*:\s*[a-z]+([-_][a-z]+)+\s*(=|,|$)",
                ],
                &[
                    "# type: ignore[arg-type]",
                    "# ty: ignore",
                    "# pyright: ignore",
                    "# pyrefly: ignore",
                    "# pyright: strict",
                    "# mypy: disable-error-code=attr-defined",
                ],
            ),
            tool!(
                "Pylint",
                &[r"^pylint\s*:\s*((disable|enable|disable-next)\s*=|skip-file)"],
                &[
                    "# pylint: disable=no-member",
                    "# pylint: enable=no-member",
                    "# pylint: disable-next=no-member",
                    "# pylint: skip-file",
                ],
            ),
            tool!(
                "coverage.py",
                &[r"(?i)^pragma\s*:?\s*no\s*(cover|branch)\b"],
                &["# pragma: no cover", "# pragma: no branch"],
            ),
            tool!("Bandit", &[r"^nosec\b"], &["# nosec B602"],),
            tool!(
                "Encoding",
                &[r"^-\*-.*-\*-$", r"^coding[:=]\s*[-\w.]+$"],
                &["# -*- coding: utf-8 -*-", "# coding: utf-8"],
            ),
            tool!(
                "Inline script metadata",
                &[r"^/// [a-zA-Z0-9-]+\n(?s:.*)\n///$"],
                &["# /// script\n# dependencies = []\n# ///"],
            ),
        ],
    ),
    group!(
        "Any language",
        Language::TypeScript,
        &[
            tool!(
                "Renovate",
                &[r"^renovate:"],
                &["// renovate: datasource=npm depName=vite"],
            ),
            tool!(
                "JetBrains IDEs",
                &[r"^@?noinspection\b"],
                &["// noinspection JSUnusedGlobalSymbols"],
            ),
        ],
    ),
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
    use super::Directives;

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
