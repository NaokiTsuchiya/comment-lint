use regex::RegexSet;

const BUILTIN: [&str; 19] = [
    r"^tflint-ignore(-file)?:",
    r"^(trivy|tfsec):ignore",
    r"^checkov:skip=",
    r"^jactionlint\s+ignore=",
    r"^shellcheck\s+(disable|enable|source|shell)=",
    r"^yamllint\s+(disable|enable)",
    r"^yaml-language-server:",
    r"^renovate:",
    r"^@ts-(expect-error|ignore|nocheck|check)\b",
    r"^/\s*<(reference|amd-)",
    r"^biome-ignore(-all|-start|-end)?\s",
    r"^eslint-(disable|enable|env)",
    r"^prettier-ignore\b",
    r"^(istanbul|c8|v8)\s+ignore\b",
    r"^@phpstan-ignore",
    r"^phpcs:(ignore|disable|enable)",
    r"^@codeCoverageIgnore",
    r"^@?noinspection\b",
    r"^@(psalm|phan)-suppress\b",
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
            "jactionlint ignore=secrets-outside-env",
            "shellcheck disable=SC2086",
            "renovate: datasource=github-releases depName=foo/bar",
            "@ts-expect-error upstream types are wrong",
            "/ <reference types=\"node\" />",
            "biome-ignore lint/suspicious/noExplicitAny: boundary",
            "eslint-disable-next-line no-console",
            "@phpstan-ignore-next-line",
            "phpcs:ignore Generic.Files.LineLength",
            "noinspection PhpUnused",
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
        ] {
            assert!(!is_directive(text), "{text}");
        }
    }
}
