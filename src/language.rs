use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Php,
    TypeScript,
    Tsx,
    JavaScript,
    Python,
    Rust,
    Yaml,
    Hcl,
    Toml,
    Shell,
    Dockerfile,
}

const DOCKERFILE_NAMES: [&str; 2] = ["Dockerfile", "Containerfile"];

pub(crate) struct Grammar {
    pub(crate) language: tree_sitter::Language,
    pub(crate) literals: &'static [&'static str],
}

pub(crate) enum Reader {
    Grammar(Grammar),
    Script,
    Dockerfile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Docs {
    Tagged,
    Rust,
    None,
}

impl Language {
    #[cfg(test)]
    pub const ALL: [Self; 11] = [
        Self::Php,
        Self::TypeScript,
        Self::Tsx,
        Self::JavaScript,
        Self::Python,
        Self::Rust,
        Self::Yaml,
        Self::Hcl,
        Self::Toml,
        Self::Shell,
        Self::Dockerfile,
    ];

    pub fn from_path(path: &Path) -> Option<Self> {
        let name = path.file_name()?.to_string_lossy();
        let extension = path.extension().and_then(|extension| extension.to_str());
        Some(match extension {
            Some("php") => Self::Php,
            Some("ts" | "mts" | "cts") => Self::TypeScript,
            Some("tsx") => Self::Tsx,
            Some("js" | "mjs" | "cjs" | "jsx") => Self::JavaScript,
            Some("py" | "pyi") => Self::Python,
            Some("rs") => Self::Rust,
            Some("yml" | "yaml") => Self::Yaml,
            Some("tf" | "hcl" | "tfvars") => Self::Hcl,
            Some("toml") => Self::Toml,
            Some("sh" | "bash") => Self::Shell,
            Some("dockerfile" | "Dockerfile" | "containerfile" | "Containerfile") => {
                Self::Dockerfile
            }
            Some("dockerignore" | "containerignore") => return None,
            _ if DOCKERFILE_NAMES.iter().any(|base| {
                name.strip_prefix(base)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
            }) =>
            {
                Self::Dockerfile
            }
            _ => return None,
        })
    }

    pub fn may_be_comment(self, line: &str) -> bool {
        let line = line.trim_start();
        let slashes = line.starts_with("//") || line.starts_with("/*");
        let hash = line.starts_with('#');
        match self {
            Self::TypeScript | Self::Tsx | Self::JavaScript | Self::Rust => slashes,
            Self::Php => slashes || hash && !line.starts_with("#["),
            Self::Hcl => slashes || hash,
            Self::Python | Self::Yaml | Self::Toml | Self::Shell | Self::Dockerfile => hash,
        }
    }

    // `Tagged` is a `/** */` block that holds tags. `Rust` is `///`, `//!`,
    // `/** */` and `/*! */`.
    pub fn docs(self) -> Docs {
        match self {
            Self::Php | Self::TypeScript | Self::Tsx | Self::JavaScript => Docs::Tagged,
            Self::Rust => Docs::Rust,
            Self::Python | Self::Yaml | Self::Hcl | Self::Toml | Self::Shell | Self::Dockerfile => {
                Docs::None
            }
        }
    }

    // whether the grammar reads `#!` on the first line as a comment
    pub fn reads_shebang_as_comment(self) -> bool {
        match self {
            Self::Python | Self::Shell => true,
            Self::Php
            | Self::TypeScript
            | Self::Tsx
            | Self::JavaScript
            | Self::Rust
            | Self::Yaml
            | Self::Hcl
            | Self::Toml
            | Self::Dockerfile => false,
        }
    }

    // a line of code that may stand above the header of a file
    pub fn is_preamble(self, index: usize, line: &str) -> bool {
        match self {
            Self::Php => line.trim() == "<?php",
            Self::TypeScript | Self::Tsx | Self::JavaScript | Self::Python | Self::Shell => {
                index == 0 && line.starts_with("#!")
            }
            Self::Rust => index == 0 && line.starts_with("#!") && !line.starts_with("#!["),
            Self::Yaml => line.trim() == "---",
            Self::Hcl | Self::Toml | Self::Dockerfile => false,
        }
    }

    pub(crate) fn reader(self) -> Reader {
        let (language, literals): (tree_sitter::Language, &[&str]) = match self {
            Self::Php => (
                tree_sitter_php::LANGUAGE_PHP.into(),
                &["string", "encapsed_string", "integer", "float"],
            ),
            Self::Python => (
                tree_sitter_python::LANGUAGE.into(),
                &["string", "concatenated_string", "integer", "float"],
            ),
            Self::Rust => (
                tree_sitter_rust::LANGUAGE.into(),
                &[
                    "string_literal",
                    "raw_string_literal",
                    "char_literal",
                    "integer_literal",
                    "float_literal",
                ],
            ),
            Self::Yaml => (
                tree_sitter_yaml::LANGUAGE.into(),
                &[
                    "double_quote_scalar",
                    "single_quote_scalar",
                    "integer_scalar",
                    "float_scalar",
                ],
            ),
            Self::Hcl => (
                tree_sitter_hcl::LANGUAGE.into(),
                &["numeric_lit", "string_lit", "quoted_template"],
            ),
            Self::Toml => (
                tree_sitter_toml_ng::LANGUAGE.into(),
                &[
                    "string",
                    "integer",
                    "float",
                    "local_date",
                    "local_date_time",
                    "local_time",
                    "offset_date_time",
                ],
            ),
            Self::Shell => (
                tree_sitter_bash::LANGUAGE.into(),
                &["string", "raw_string", "ansi_c_string", "number"],
            ),
            Self::TypeScript | Self::Tsx | Self::JavaScript => return Reader::Script,
            Self::Dockerfile => return Reader::Dockerfile,
        };
        Reader::Grammar(Grammar { language, literals })
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::Language;

    #[test]
    fn tells_which_lines_may_be_comments() {
        let cases = [
            (Language::Php, "//|/*|#", "#[|a // b"),
            (Language::TypeScript, "//|/*", "#|a"),
            (Language::Tsx, "//|/*", "#|a"),
            (Language::JavaScript, "//|/*", "#|a"),
            (Language::Rust, "//|/*", "#|a"),
            (Language::Hcl, "//|/*|#", "a"),
            (Language::Python, "#", "//|a"),
            (Language::Yaml, "#", "//|a # b"),
            (Language::Toml, "#", "//|a"),
            (Language::Shell, "#", "//|/*|a"),
            (Language::Dockerfile, "#", "//|a"),
        ];
        for (language, comments, others) in cases {
            for line in comments.split('|') {
                assert!(language.may_be_comment(&format!(" \t{line}")), "{line}");
            }
            for line in others.split('|') {
                assert!(!language.may_be_comment(line), "{language:?} {line}");
            }
        }
    }

    #[test]
    fn picks_the_language_by_extension_or_name() {
        let cases = [
            ("a.php", Some(Language::Php)),
            ("a.ts", Some(Language::TypeScript)),
            ("a.mts", Some(Language::TypeScript)),
            ("a.cts", Some(Language::TypeScript)),
            ("a.d.ts", Some(Language::TypeScript)),
            ("a.tsx", Some(Language::Tsx)),
            ("a.js", Some(Language::JavaScript)),
            ("a.mjs", Some(Language::JavaScript)),
            ("a.cjs", Some(Language::JavaScript)),
            ("a.jsx", Some(Language::JavaScript)),
            ("a.py", Some(Language::Python)),
            ("a.pyi", Some(Language::Python)),
            ("a.pyc", None),
            ("a.rs", Some(Language::Rust)),
            ("a.yml", Some(Language::Yaml)),
            ("dir/a.yaml", Some(Language::Yaml)),
            ("main.tf", Some(Language::Hcl)),
            (".tflint.hcl", Some(Language::Hcl)),
            ("prod.tfvars", Some(Language::Hcl)),
            (".mise.toml", Some(Language::Toml)),
            ("a.sh", Some(Language::Shell)),
            ("bin/a.bash", Some(Language::Shell)),
            ("Dockerfile", Some(Language::Dockerfile)),
            ("docker/Dockerfile.dev", Some(Language::Dockerfile)),
            ("Containerfile", Some(Language::Dockerfile)),
            ("Containerfile.test", Some(Language::Dockerfile)),
            ("app.dockerfile", Some(Language::Dockerfile)),
            ("app.Dockerfile", Some(Language::Dockerfile)),
            ("app.containerfile", Some(Language::Dockerfile)),
            ("app.Containerfile", Some(Language::Dockerfile)),
            ("Dockerfile.toml", Some(Language::Toml)),
            ("Dockerfile.dockerignore", None),
            ("Containerfile.containerignore", None),
            (".dockerignore", None),
            ("Dockerfiles", None),
            ("dockerfile", None),
            ("MyDockerfile", None),
            ("a.zsh", None),
            ("mise.lock", None),
            ("README.md", None),
            ("Makefile", None),
            ("ts", None),
            ("a.TS", None),
        ];
        for (path, expected) in cases {
            assert_eq!(Language::from_path(Path::new(path)), expected, "{path}");
        }
    }
}
