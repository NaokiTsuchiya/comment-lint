use regex::RegexSet;

const BUILTIN: [&str; 47] = [
    r"^tflint-ignore(-file)?:",
    r"^(trivy|tfsec):ignore",
    r"^checkov:skip=",
    r"^(arbitre|j?actionlint)\s+ignore=",
    r"^zizmor:\s*ignore\[",
    r"^shellcheck\s+(disable|enable|external-sources|source|source-path|shell)=",
    r"^hadolint\s+(global\s+)?(ignore|shell)=",
    r"^syntax\s*=\s*[\w.:@-]+/[\w.:/@-]+$",
    r"^escape\s*=\s*[\\`]$",
    r"^check\s*=\s*(skip|error)=\S+$",
    r"^yamllint\s+(disable|enable)",
    r"^yaml-language-server:",
    r"^renovate:",
    r"^@ts-(expect-error|ignore|nocheck|check)\b",
    r"^/\s*<(reference|amd-)",
    r"^biome-ignore(-all|-start|-end)?\s",
    r"^oxlint-(disable|enable)",
    r"^eslint-(disable|enable|env)",
    r"^prettier-ignore\b",
    r"^(istanbul|c8|v8)\s+ignore\b",
    r"^@phpstan-ignore",
    r"^phpcs:(ignore|disable|enable)",
    r"^@codeCoverageIgnore",
    r"^@?noinspection\b",
    r"^@(psalm|phan)-suppress\b",
    r"^@mago-(ignore|expect)\b",
    r"^[@#]__(PURE|NO_SIDE_EFFECTS)__",
    r"^(webpack|turbopack)[A-Z][A-Za-z]*:",
    r"^@vite-ignore\b",
    r"^@(jest|vitest)-(environment|config)",
    r"^@jsx(Runtime|ImportSource|Frag)?\s",
    r"^:schema\s",
    r"(?i)^((ruff|flake8)\s*:\s*)?noqa\b",
    r"^ruff\s*:\s*(ignore|file-ignore|disable|enable)\[",
    r"^(ruff\s*:\s*)?isort\s*:\s*(skip_file|skip|on|off|split)\b",
    r"^fmt\s*:\s*(on|off|skip)\s*(#|$)",
    r"^yapf\s*:\s*(disable|enable)\b",
    r"^type\s*:\s*ignore\s*(\[|#|$)",
    r"^(ty|pyright|pyrefly)\s*:\s*ignore(\s|\[|$)",
    r"^pyright\s*:\s*(basic|standard|strict|report\w+\s*=)",
    r"^mypy\s*:\s*[a-z]+([-_][a-z]+)+\s*(=|,|$)",
    r"^pylint\s*:\s*((disable|enable|disable-next)\s*=|skip-file)",
    r"(?i)^pragma\s*:?\s*no\s*(cover|branch)\b",
    r"^nosec\b",
    r"^-\*-.*-\*-$",
    r"^coding[:=]\s*[-\w.]+$",
    r"^/// [a-zA-Z0-9-]+\n(?s:.*)\n///$",
];

#[derive(Debug, Clone)]
pub struct Directives(RegexSet);

impl Directives {
    pub fn new(extra: &[String]) -> Result<Self, regex::Error> {
        RegexSet::new(
            BUILTIN
                .iter()
                .copied()
                .chain(extra.iter().map(String::as_str)),
        )
        .map(Self)
    }

    pub fn is_match(&self, text: &str) -> bool {
        self.0.is_match(text)
    }
}

#[cfg(test)]
mod tests {
    use regex::Regex;

    use super::{BUILTIN, Directives};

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
    fn the_readme_lists_every_built_in_directive() {
        let readme = include_str!("../README.md");
        let table = readme
            .lines()
            .skip_while(|line| *line != "| For | Tool | Directives |")
            .skip(2)
            .take_while(|line| line.starts_with('|'));
        let code = Regex::new("`([^`]+)`").unwrap();
        let listed: Vec<[String; 2]> = table
            .flat_map(|row| code.captures_iter(row))
            .map(|found| found[1].trim_start_matches('#').replacen("///", "/", 1))
            .map(|text| text.replace("[...]", "[a]"))
            .map(|text| [format!("{text} "), text])
            .collect();
        for forms in &listed {
            assert!(forms.iter().any(|text| is_directive(text)), "{forms:?}");
        }
        let missing: Vec<&str> = BUILTIN
            .into_iter()
            .filter(|pattern| {
                let pattern = Regex::new(pattern).unwrap();
                !listed.iter().flatten().any(|text| pattern.is_match(text))
            })
            .collect();
        assert_eq!(missing, [r"^/// [a-zA-Z0-9-]+\n(?s:.*)\n///$"]);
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
