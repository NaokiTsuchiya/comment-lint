use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Php,
    TypeScript,
    Tsx,
    JavaScript,
    Yaml,
    Hcl,
    Toml,
}

impl Language {
    #[cfg(test)]
    pub const ALL: [Self; 7] = [
        Self::Php,
        Self::TypeScript,
        Self::Tsx,
        Self::JavaScript,
        Self::Yaml,
        Self::Hcl,
        Self::Toml,
    ];

    pub fn from_path(path: &Path) -> Option<Self> {
        Some(match path.extension()?.to_str()? {
            "php" => Self::Php,
            "ts" | "mts" | "cts" => Self::TypeScript,
            "tsx" => Self::Tsx,
            "js" | "mjs" | "cjs" | "jsx" => Self::JavaScript,
            "yml" | "yaml" => Self::Yaml,
            "tf" | "hcl" | "tfvars" => Self::Hcl,
            "toml" => Self::Toml,
            _ => return None,
        })
    }

    pub(crate) fn grammar(self) -> tree_sitter::Language {
        match self {
            Self::Php => tree_sitter_php::LANGUAGE_PHP.into(),
            Self::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            Self::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
            Self::JavaScript => tree_sitter_javascript::LANGUAGE.into(),
            Self::Yaml => tree_sitter_yaml::LANGUAGE.into(),
            Self::Hcl => tree_sitter_hcl::LANGUAGE.into(),
            Self::Toml => tree_sitter_toml_ng::LANGUAGE.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::Language;

    #[test]
    fn picks_the_language_by_extension() {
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
            ("a.yml", Some(Language::Yaml)),
            ("dir/a.yaml", Some(Language::Yaml)),
            ("main.tf", Some(Language::Hcl)),
            (".tflint.hcl", Some(Language::Hcl)),
            ("prod.tfvars", Some(Language::Hcl)),
            (".mise.toml", Some(Language::Toml)),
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
