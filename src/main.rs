use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};
use comment_lint::config::{Config, Settings};
use comment_lint::extract::{Comment, Kind, extract};
use comment_lint::git::{self, Added, Location};
use comment_lint::language::Language;
use comment_lint::rules::{self, RULES, Violation};
use serde::Serialize;

#[derive(Parser)]
#[command(version, about = "Lint and list code comments")]
struct Cli {
    #[arg(
        long,
        global = true,
        value_name = "FILE",
        help = "Config file (default: the nearest comment-lint.toml or .comment-lint.toml from the current directory up to the repository root)"
    )]
    config: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "Report comments that break the rules")]
    Check(CheckArgs),
    #[command(about = "List comments, leaving out tool directives and allowed trailing notes")]
    List(ListArgs),
    #[command(about = "Describe a rule, or every rule without an argument")]
    Explain(ExplainArgs),
}

#[derive(Args)]
struct Selection {
    #[arg(
        help = "Files or directories to read (default: every file git knows under the current directory)"
    )]
    paths: Vec<PathBuf>,
    #[arg(
        long,
        value_name = "REF",
        help = "Only comments on lines added or changed since the merge base with REF"
    )]
    changed_since: Option<String>,
}

#[derive(Args)]
struct CheckArgs {
    #[command(flatten)]
    selection: Selection,
    #[arg(long, value_enum, default_value_t = CheckFormat::Text)]
    format: CheckFormat,
}

#[derive(Args)]
struct ListArgs {
    #[command(flatten)]
    selection: Selection,
    #[arg(long, value_enum, default_value_t = ListFormat::Text)]
    format: ListFormat,
    #[arg(long, help = "Include tool directives and allowed trailing notes")]
    all: bool,
}

#[derive(Args)]
struct ExplainArgs {
    rule: Option<String>,
}

#[derive(Clone, Copy, ValueEnum)]
enum CheckFormat {
    Text,
    Github,
    Json,
}

#[derive(Clone, Copy, ValueEnum)]
enum ListFormat {
    Text,
    Json,
}

#[derive(Serialize)]
struct Located<T: Serialize> {
    path: String,
    #[serde(flatten)]
    item: T,
}

struct Project {
    location: Location,
    settings: Settings,
    base: PathBuf,
}

impl Project {
    fn open(config: Option<&Path>) -> Result<Self, Failure> {
        let location = Location::current()?;
        let (config, base) = Config::load(config, &location)?;
        Ok(Self {
            location,
            settings: config.compile()?,
            base,
        })
    }
}

struct Source {
    path: PathBuf,
    from_root: PathBuf,
    language: Language,
    text: String,
    comments: Vec<Comment>,
}

type Failure = Box<dyn std::error::Error>;

const FAILED: u8 = 2;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let outcome = match &cli.command {
        Command::Check(args) => check(args, cli.config.as_deref()),
        Command::List(args) => list(args, cli.config.as_deref()),
        Command::Explain(args) => explain(args),
    };
    match outcome {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("comment-lint: {error}");
            ExitCode::from(FAILED)
        }
    }
}

fn read(
    selection: &Selection,
    project: &Project,
) -> Result<(Vec<Source>, Option<Added>, bool), Failure> {
    let added = selection
        .changed_since
        .as_deref()
        .map(|reference| Added::since(reference, &project.location))
        .transpose()?;
    let mut sources = Vec::new();
    let mut clean = true;
    for path in git::list_files(&selection.paths)? {
        let Some(language) = Language::from_path(&path) else {
            continue;
        };
        let from_root = project.location.from_root(&path);
        let from_base = git::relative_to(&from_root, &project.base);
        if !path.is_file() || project.settings.exclude.is_match(&from_base) {
            continue;
        }
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => {
                eprintln!("comment-lint: {}: {error}", path.display());
                clean = false;
                continue;
            }
        };
        let extraction = extract(&text, language);
        if extraction.syntax_error {
            eprintln!(
                "comment-lint: {}: syntax error, comments may be incomplete",
                path.display()
            );
        }
        sources.push(Source {
            path,
            from_root,
            language,
            text,
            comments: extraction.comments,
        });
    }
    Ok((sources, added, clean))
}

fn touched(added: &Option<Added>, path: &Path, first: usize, last: usize) -> bool {
    added
        .as_ref()
        .is_none_or(|added| added.touches(path, first, last))
}

fn check(args: &CheckArgs, config: Option<&Path>) -> Result<u8, Failure> {
    let project = Project::open(config)?;
    let settings = &project.settings;
    let (sources, added, clean) = read(&args.selection, &project)?;
    let mut found: Vec<Located<Violation>> = Vec::new();
    for source in &sources {
        let violations = rules::check(&source.text, source.language, &source.comments, settings);
        found.extend(
            violations
                .into_iter()
                .filter(|violation| {
                    touched(
                        &added,
                        &source.from_root,
                        violation.line,
                        violation.end_line,
                    )
                })
                .map(|item| Located {
                    path: source.path.display().to_string(),
                    item,
                }),
        );
    }
    match args.format {
        CheckFormat::Json => println!("{}", serde_json::to_string_pretty(&found)?),
        CheckFormat::Text => {
            for Located { path, item } in &found {
                println!(
                    "{path}:{}:{}: {} [{}]",
                    item.line, item.column, item.message, item.rule
                );
            }
        }
        CheckFormat::Github => {
            for Located { path, item } in &found {
                println!(
                    "::error file={},line={},col={},title=comment-lint/{}::{}",
                    escape_property(path),
                    item.line,
                    item.column,
                    item.rule,
                    escape_data(&item.message)
                );
            }
        }
    }
    if !found.is_empty() {
        eprintln!("comment-lint: {} violation(s)", found.len());
    }
    Ok(if !clean {
        FAILED
    } else if found.is_empty() {
        0
    } else {
        1
    })
}

fn escape_data(text: &str) -> String {
    text.replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

fn escape_property(text: &str) -> String {
    escape_data(text).replace(':', "%3A").replace(',', "%2C")
}

fn list(args: &ListArgs, config: Option<&Path>) -> Result<u8, Failure> {
    let project = Project::open(config)?;
    let settings = &project.settings;
    let (sources, added, clean) = read(&args.selection, &project)?;
    let mut found: Vec<Located<Comment>> = Vec::new();
    for source in sources {
        let path = source.path;
        found.extend(
            source
                .comments
                .into_iter()
                .filter(|comment| args.all || !is_tool_comment(comment, settings))
                .filter(|comment| {
                    touched(&added, &source.from_root, comment.line, comment.end_line)
                })
                .map(|item| Located {
                    path: path.display().to_string(),
                    item,
                }),
        );
    }
    match args.format {
        ListFormat::Json => println!("{}", serde_json::to_string_pretty(&found)?),
        ListFormat::Text => {
            for Located { path, item } in &found {
                println!("{path}:{}: {}", item.line, item.text.replace('\n', " "));
            }
        }
    }
    Ok(if clean { 0 } else { FAILED })
}

fn is_tool_comment(comment: &Comment, settings: &Settings) -> bool {
    let allowed_note = comment.kind == Kind::Line
        && comment.trailing
        && settings.trailing_note.as_ref().is_some_and(|rule| {
            rule.allow
                .iter()
                .any(|allow| allow.permits(&comment.code, &comment.text))
        });
    allowed_note || settings.directives.is_match(&comment.text)
}

fn explain(args: &ExplainArgs) -> Result<u8, Failure> {
    let Some(id) = &args.rule else {
        for rule in &RULES {
            println!("{:<18}{}", rule.id, rule.summary);
        }
        return Ok(0);
    };
    let rule = RULES
        .iter()
        .find(|rule| rule.id == id)
        .ok_or_else(|| format!("unknown rule: {id}"))?;
    println!("{}\n\n{}\n\n{}", rule.id, rule.summary, rule.detail);
    Ok(0)
}
