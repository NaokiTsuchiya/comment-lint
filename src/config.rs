use std::borrow::Cow;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use globset::{Glob, GlobSet, GlobSetBuilder};
use regex::Regex;
use serde::Deserialize;
use serde::de::value::MapAccessDeserializer;
use serde::de::{Deserializer, MapAccess, Visitor};

use crate::directive::Directives;
use crate::git::Location;
use crate::tag;

const FILE_NAMES: [&str; 2] = ["comment-lint.toml", ".comment-lint.toml"];

const DEFAULT_TAGS: [&str; 75] = [
    "param",
    "return",
    "returns",
    "var",
    "type",
    "typedef",
    "throws",
    "template",
    "template-*",
    "extends",
    "implements",
    "use",
    "mixin",
    "property",
    "property-*",
    "prop",
    "method",
    "callback",
    "enum",
    "this",
    "satisfies",
    "import",
    "override",
    "overload",
    "deprecated",
    "internal",
    "inheritDoc",
    "readonly",
    "inheritdoc",
    "api",
    "final",
    "global",
    "no-named-arguments",
    "no-seal-methods",
    "no-seal-properties",
    "param-closure-this",
    "param-out",
    "pure",
    "seal-methods",
    "seal-properties",
    "after",
    "afterClass",
    "backupGlobals",
    "backupStaticAttributes",
    "backupStaticProperties",
    "before",
    "beforeClass",
    "covers",
    "coversDefaultClass",
    "coversNothing",
    "dataProvider",
    "depends",
    "doesNotPerformAssertions",
    "excludeGlobalVariableFromBackup",
    "excludeStaticPropertyFromBackup",
    "group",
    "large",
    "medium",
    "postCondition",
    "preCondition",
    "preserveGlobalState",
    "requires",
    "runClassInSeparateProcess",
    "runInSeparateProcess",
    "runTestsInSeparateProcesses",
    "small",
    "test",
    "testWith",
    "testdox",
    "ticket",
    "uses",
    "usesDefaultClass",
    "phpstan-*",
    "psalm-*",
    "phan-*",
];

#[derive(Debug)]
pub struct ConfigError(String);

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ConfigError {}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    exclude: Vec<String>,
    directives: DirectivesConfig,
    rules: RulesConfig,
    overrides: Vec<OverrideConfig>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OverrideConfig {
    files: Vec<String>,
    disable: Vec<RuleName>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum RuleName {
    BlockComment,
    Docblock,
    FileHeader,
    MaxLines,
    RequiredPattern,
    ForbiddenPattern,
    TrailingNote,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct DirectivesConfig {
    extra: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
struct RulesConfig {
    block_comment: ToggleConfig,
    docblock: DocblockConfig,
    file_header: ToggleConfig,
    max_lines: MaxLinesConfig,
    required_pattern: RequiredPatternConfig,
    forbidden_pattern: ForbiddenPatternConfig,
    trailing_note: TrailingNoteConfig,
}

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ToggleConfig {
    enabled: bool,
    message: Option<String>,
}

impl Default for ToggleConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            message: None,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
struct DocblockConfig {
    enabled: bool,
    message: Option<String>,
    tags: Vec<String>,
    no_description: Vec<String>,
}

impl Default for DocblockConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            message: None,
            tags: DEFAULT_TAGS.iter().map(ToString::to_string).collect(),
            no_description: Vec::new(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct MaxLinesConfig {
    enabled: bool,
    message: Option<String>,
    max: usize,
}

impl Default for MaxLinesConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            message: None,
            max: 2,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct RequiredPatternConfig {
    enabled: bool,
    message: Option<String>,
    pattern: Option<String>,
}

impl Default for RequiredPatternConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            message: None,
            pattern: None,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ForbiddenPatternConfig {
    enabled: bool,
    message: Option<String>,
    patterns: Vec<ForbiddenConfig>,
    except: Vec<String>,
}

#[derive(Debug)]
struct ForbiddenConfig(ForbiddenTable);

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ForbiddenTable {
    pattern: String,
    message: Option<String>,
    #[serde(default)]
    except: Vec<String>,
}

impl<'de> Deserialize<'de> for ForbiddenConfig {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ForbiddenVisitor)
    }
}

struct ForbiddenVisitor;

impl<'de> Visitor<'de> for ForbiddenVisitor {
    type Value = ForbiddenConfig;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a regex, or a table with pattern, message and except")
    }

    fn visit_str<E>(self, pattern: &str) -> Result<Self::Value, E> {
        Ok(ForbiddenConfig(ForbiddenTable {
            pattern: pattern.to_string(),
            message: None,
            except: Vec::new(),
        }))
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        ForbiddenTable::deserialize(MapAccessDeserializer::new(map)).map(ForbiddenConfig)
    }
}

impl Default for ForbiddenPatternConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            message: None,
            patterns: Vec::new(),
            except: Vec::new(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
struct TrailingNoteConfig {
    enabled: bool,
    message: Option<String>,
    max_length: usize,
    forbidden: Vec<String>,
    allow: Vec<AllowConfig>,
}

impl Default for TrailingNoteConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            message: None,
            max_length: 60,
            forbidden: Vec::new(),
            allow: Vec::new(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AllowConfig {
    code: String,
    text: Option<String>,
    message: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub exclude: GlobSet,
    pub directives: Directives,
    pub block_comment: Option<Toggle>,
    pub docblock: Option<Docblock>,
    pub file_header: Option<Toggle>,
    pub max_lines: Option<MaxLines>,
    pub required_pattern: Option<RequiredPattern>,
    pub forbidden_pattern: Option<ForbiddenPattern>,
    pub trailing_note: Option<TrailingNote>,
    overrides: Vec<Override>,
}

#[derive(Debug, Clone)]
struct Override {
    files: GlobSet,
    disable: Vec<RuleName>,
}

impl Settings {
    pub fn for_path(&self, path: &Path) -> Cow<'_, Self> {
        let disabled: Vec<RuleName> = self
            .overrides
            .iter()
            .filter(|entry| entry.files.is_match(path))
            .flat_map(|entry| entry.disable.iter().copied())
            .collect();
        if disabled.is_empty() {
            return Cow::Borrowed(self);
        }
        let mut settings = self.clone();
        for rule in disabled {
            settings.disable(rule);
        }
        Cow::Owned(settings)
    }

    fn disable(&mut self, rule: RuleName) {
        match rule {
            RuleName::BlockComment => self.block_comment = None,
            RuleName::Docblock => self.docblock = None,
            RuleName::FileHeader => self.file_header = None,
            RuleName::MaxLines => self.max_lines = None,
            RuleName::RequiredPattern => self.required_pattern = None,
            RuleName::ForbiddenPattern => self.forbidden_pattern = None,
            RuleName::TrailingNote => self.trailing_note = None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Toggle {
    pub message: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Docblock {
    pub message: Option<String>,
    exact: Vec<String>,
    prefixes: Vec<String>,
    no_description: Vec<String>,
}

impl Docblock {
    pub fn forbids_description(&self, tag: &str) -> bool {
        self.no_description.iter().any(|name| name == tag)
    }

    pub fn allows(&self, tag: &str) -> bool {
        self.exact.iter().any(|exact| exact == tag)
            || self.prefixes.iter().any(|prefix| tag.starts_with(prefix))
    }
}

#[derive(Debug, Clone)]
pub struct MaxLines {
    pub message: Option<String>,
    pub max: usize,
}

#[derive(Debug, Clone)]
pub struct RequiredPattern {
    pub message: Option<String>,
    pub pattern: Regex,
}

#[derive(Debug, Clone)]
pub struct ForbiddenPattern {
    pub patterns: Vec<Forbidden>,
}

#[derive(Debug, Clone)]
pub struct Forbidden {
    pub pattern: Regex,
    pub message: Option<String>,
    pub except: Vec<Regex>,
}

#[derive(Debug, Clone)]
pub struct TrailingNote {
    pub message: Option<String>,
    pub max_length: usize,
    pub forbidden: Vec<Regex>,
    pub allow: Vec<Allow>,
}

#[derive(Debug, Clone)]
pub struct Allow {
    pub code: Regex,
    pub text: Option<Regex>,
    pub message: Option<String>,
}

impl Allow {
    pub fn permits(&self, code: &str, text: &str) -> bool {
        self.code.is_match(code)
            && self
                .text
                .as_ref()
                .is_none_or(|pattern| pattern.is_match(text))
    }
}

impl Config {
    pub fn load(
        explicit: Option<&Path>,
        location: &Location,
    ) -> Result<(Self, PathBuf), ConfigError> {
        if let Some(path) = explicit {
            return Ok((Self::read(path)?, PathBuf::new()));
        }
        for (up, directory) in location.ancestors() {
            for name in FILE_NAMES {
                let path = up.join(name);
                if path.is_file() {
                    return Ok((Self::read(&path)?, directory.to_path_buf()));
                }
            }
        }
        Ok((Self::default(), PathBuf::new()))
    }

    fn read(path: &Path) -> Result<Self, ConfigError> {
        let text = fs::read_to_string(path)
            .map_err(|error| ConfigError(format!("{}: {error}", path.display())))?;
        Self::parse(&text)
            .map_err(|ConfigError(message)| ConfigError(format!("{}: {message}", path.display())))
    }

    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        toml::from_str(text).map_err(|error| ConfigError(error.to_string()))
    }

    pub fn compile(self) -> Result<Settings, ConfigError> {
        let rules = self.rules;
        Ok(Settings {
            exclude: globs(&self.exclude)
                .map_err(|error| ConfigError(format!("exclude: {error}")))?,
            directives: Directives::new(&self.directives.extra)
                .map_err(|error| ConfigError(format!("directives.extra: {error}")))?,
            block_comment: rules.block_comment.enabled.then_some(Toggle {
                message: rules.block_comment.message,
            }),
            docblock: match rules.docblock.enabled {
                false => None,
                true => Some(docblock(rules.docblock)?),
            },
            file_header: rules.file_header.enabled.then_some(Toggle {
                message: rules.file_header.message,
            }),
            max_lines: rules.max_lines.enabled.then_some(MaxLines {
                message: rules.max_lines.message,
                max: rules.max_lines.max,
            }),
            required_pattern: match rules
                .required_pattern
                .pattern
                .filter(|_| rules.required_pattern.enabled)
            {
                None => None,
                Some(pattern) => Some(RequiredPattern {
                    message: rules.required_pattern.message,
                    pattern: regex("rules.required-pattern.pattern", &pattern)?,
                }),
            },
            forbidden_pattern: match rules.forbidden_pattern.enabled
                && !rules.forbidden_pattern.patterns.is_empty()
            {
                false => None,
                true => Some(forbidden_pattern(rules.forbidden_pattern)?),
            },
            trailing_note: match rules.trailing_note.enabled {
                false => None,
                true => Some(TrailingNote {
                    message: rules.trailing_note.message,
                    max_length: rules.trailing_note.max_length,
                    forbidden: regexes(
                        "rules.trailing-note.forbidden",
                        &rules.trailing_note.forbidden,
                    )?,
                    allow: rules
                        .trailing_note
                        .allow
                        .into_iter()
                        .map(allow)
                        .collect::<Result<_, _>>()?,
                }),
            },
            overrides: self
                .overrides
                .into_iter()
                .map(|entry| {
                    Ok(Override {
                        files: globs(&entry.files)
                            .map_err(|error| ConfigError(format!("overrides.files: {error}")))?,
                        disable: entry.disable,
                    })
                })
                .collect::<Result<_, ConfigError>>()?,
        })
    }
}

fn globs(patterns: &[String]) -> Result<GlobSet, globset::Error> {
    let mut set = GlobSetBuilder::new();
    for pattern in patterns {
        set.add(Glob::new(pattern)?);
    }
    set.build()
}

fn docblock(config: DocblockConfig) -> Result<Docblock, ConfigError> {
    let is_name = |name: &str| {
        name.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    };
    let mut exact = Vec::new();
    let mut prefixes = Vec::new();
    for tag in config.tags {
        match tag.strip_suffix('*') {
            Some(prefix) if is_name(prefix) => prefixes.push(prefix.to_string()),
            None if is_name(&tag) && !tag.is_empty() => exact.push(tag),
            _ => {
                return Err(ConfigError(format!(
                    "rules.docblock.tags: `{tag}` is not a tag name: use letters, digits, - and _ without the @, and * only at the end"
                )));
            }
        }
    }
    if let Some(tag) = config.no_description.iter().find(|tag| !tag::is_typed(tag)) {
        return Err(ConfigError(format!(
            "rules.docblock.no-description: `{tag}` is not a tag with a type, such as param or return"
        )));
    }
    Ok(Docblock {
        message: config.message,
        exact,
        prefixes,
        no_description: config.no_description,
    })
}

fn forbidden_pattern(config: ForbiddenPatternConfig) -> Result<ForbiddenPattern, ConfigError> {
    let shared = regexes("rules.forbidden-pattern.except", &config.except)?;
    let patterns = config
        .patterns
        .into_iter()
        .map(|ForbiddenConfig(entry)| {
            let own = regexes("rules.forbidden-pattern.patterns.except", &entry.except)?;
            Ok(Forbidden {
                pattern: regex("rules.forbidden-pattern.patterns", &entry.pattern)?,
                message: entry.message.or_else(|| config.message.clone()),
                except: shared.iter().cloned().chain(own).collect(),
            })
        })
        .collect::<Result<_, ConfigError>>()?;
    Ok(ForbiddenPattern { patterns })
}

fn allow(config: AllowConfig) -> Result<Allow, ConfigError> {
    Ok(Allow {
        code: regex("rules.trailing-note.allow.code", &config.code)?,
        text: config
            .text
            .as_deref()
            .map(|text| regex("rules.trailing-note.allow.text", text))
            .transpose()?,
        message: config.message,
    })
}

fn regex(field: &str, pattern: &str) -> Result<Regex, ConfigError> {
    Regex::new(pattern).map_err(|error| ConfigError(format!("{field}: {error}")))
}

fn regexes(field: &str, patterns: &[String]) -> Result<Vec<Regex>, ConfigError> {
    patterns
        .iter()
        .map(|pattern| regex(field, pattern))
        .collect()
}
