mod actions;
mod config;
mod directive;
mod dockerfile;
mod extract;
mod git;
mod language;
mod rules;
mod run_state;
mod script;
mod tag;
#[cfg(test)]
mod tests;
mod yaml;

use std::fs;
use std::io::{self, Write as _};
use std::num::NonZero;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use crate::config::{Config, Settings};
use crate::extract::{Comment, extract, unread_lines};
use crate::git::{Added, Lines, Location};
use crate::language::Language;
use crate::rules::{RULES, Violation};
use crate::script::RECURSIVE_PARSER_STACK_SIZE;
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde::Serialize;

// constraint: malloc of musl takes one lock for every thread, in tree-sitter too
#[cfg(target_env = "musl")]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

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
    #[command(
        about = "List comments, leaving out tool directives, allowed trailing notes and docblocks that hold only types"
    )]
    List(ListArgs),
    #[command(about = "Describe a rule, or every rule without an argument")]
    Explain(ExplainArgs),
}

#[derive(Args)]
struct Selection {
    #[arg(
        help = "Files or directories to read, not patterns (default: every file git knows under the current directory)"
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
    #[arg(
        long,
        help = "Include tool directives, allowed trailing notes and docblocks that hold only types"
    )]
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

#[derive(Serialize)]
struct CheckReport<'a> {
    violations: &'a [Located<Violation>],
    errors: &'a [ReadError],
}

#[derive(Serialize)]
struct ListReport<'a> {
    comments: &'a [Located<Comment>],
    errors: &'a [ReadError],
}

#[derive(Serialize)]
struct ReadError {
    path: String,
    kind: ErrorKind,
    message: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    lines: Vec<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum ErrorKind {
    Syntax,
    Unread,
    Read,
}

impl ReadError {
    fn new(path: &Path, kind: ErrorKind, message: impl ToString) -> Self {
        Self {
            path: path.display().to_string(),
            kind,
            message: message.to_string(),
            lines: Vec::new(),
        }
    }
}

const SHOWN_LINES: usize = 5;

impl ReadError {
    fn syntax(path: &Path, lines: Vec<usize>) -> Self {
        if lines.is_empty() {
            let message = "syntax error, comments may be incomplete";
            return Self::new(path, ErrorKind::Syntax, message);
        }
        let shown: Vec<String> = lines
            .iter()
            .take(SHOWN_LINES)
            .map(ToString::to_string)
            .collect();
        let more = match lines.len().saturating_sub(SHOWN_LINES) {
            0 => String::new(),
            more => format!(" and {more} more"),
        };
        let message = format!(
            "syntax error, lines that look like comments were not read: {}{more}",
            shown.join(", ")
        );
        Self {
            lines,
            ..Self::new(path, ErrorKind::Unread, message)
        }
    }
}

struct Input {
    sources: Vec<Source>,
    errors: Vec<ReadError>,
}

impl Input {
    fn report(&mut self, error: ReadError) {
        warn(format_args!("{}: {}", error.path, error.message));
        self.errors.push(error);
    }

    fn is_complete(&self) -> bool {
        self.errors
            .iter()
            .all(|error| error.kind == ErrorKind::Syntax)
    }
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

struct Candidate {
    path: PathBuf,
    from_base: PathBuf,
    language: Language,
    wanted: Lines,
}

struct Source {
    path: PathBuf,
    from_base: PathBuf,
    language: Language,
    text: String,
    comments: Vec<Comment>,
    wanted: Lines,
}

impl Source {
    fn locate<T: Serialize>(
        &self,
        items: Vec<T>,
        lines: impl Fn(&T) -> (usize, usize),
    ) -> impl Iterator<Item = Located<T>> {
        items
            .into_iter()
            .filter(move |item| {
                let (line, end_line) = lines(item);
                self.wanted.touch(line, end_line)
            })
            .map(|item| Located {
                path: self.path.display().to_string(),
                item,
            })
    }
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
            warn(format_args!("{error}"));
            ExitCode::from(FAILED)
        }
    }
}

fn warn(message: std::fmt::Arguments) {
    let _ = writeln!(io::stderr(), "comment-lint: {message}");
}

fn emit(text: &str) -> Result<(), Failure> {
    let mut stdout = io::stdout().lock();
    match stdout
        .write_all(text.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(format!("failed to write to stdout: {error}").into()),
        Ok(()) => Ok(()),
    }
}

fn without_bom(mut text: String) -> String {
    if text.starts_with('\u{feff}') {
        text.drain(..'\u{feff}'.len_utf8());
    }
    text
}

fn is_named(path: &Path, names: &[PathBuf]) -> bool {
    names
        .iter()
        .any(|name| resolve_directory(name) == resolve_directory(path))
}

fn resolve_directory(path: &Path) -> Option<PathBuf> {
    let path = Path::new(".").join(path);
    let directory = path.parent()?.canonicalize().ok()?;
    Some(directory.join(path.file_name()?))
}

fn read(selection: &Selection, project: &Project) -> Result<Input, Failure> {
    let added = selection
        .changed_since
        .as_deref()
        .map(|reference| Added::since(reference, &project.location))
        .transpose()?;
    let mut input = Input {
        sources: Vec::new(),
        errors: Vec::new(),
    };
    for path in &selection.paths {
        if let Err(error) = fs::metadata(path) {
            input.report(ReadError::new(path, ErrorKind::Read, error));
        }
    }
    let files = git::list_files(&selection.paths)?;
    let candidates = candidates(&files, selection, project, added.as_ref());
    if candidates.is_empty() {
        for reason in reasons_to_read_nothing(&files, selection, project) {
            warn(format_args!("{reason}"));
        }
    }
    for (source, error) in in_parallel(&candidates, load) {
        input.sources.extend(source);
        if let Some(error) = error {
            input.report(error);
        }
    }
    Ok(input)
}

fn candidates(
    files: &[PathBuf],
    selection: &Selection,
    project: &Project,
    added: Option<&Added>,
) -> Vec<Candidate> {
    let mut candidates = Vec::new();
    for path in files {
        let from_root = project.location.path_from_root(path);
        let wanted = match added {
            None => Lines::All,
            Some(added) => match added.lines(&from_root) {
                None => continue,
                Some(lines) => lines.clone(),
            },
        };
        let Ok(language) = readable_language(path, selection, project) else {
            continue;
        };
        candidates.push(Candidate {
            path: path.clone(),
            from_base: git::relative_to(&from_root, &project.base),
            language,
            wanted,
        });
    }
    candidates
}

fn readable_language(
    path: &Path,
    selection: &Selection,
    project: &Project,
) -> Result<Language, &'static str> {
    let language =
        Language::from_path(path).ok_or("its name is not one of a supported language")?;
    if path.is_symlink() && !is_named(path, &selection.paths) {
        return Err("it is a symbolic link");
    }
    if !path.is_file() {
        return Err("it is not a file");
    }
    let from_root = project.location.path_from_root(path);
    let from_base = git::relative_to(&from_root, &project.base);
    if project.settings.exclude.is_match(&from_base) {
        return Err("`exclude` in the config leaves it out");
    }
    Ok(language)
}

const SHOWN_PATHS: usize = 5;

fn reasons_to_read_nothing(
    files: &[PathBuf],
    selection: &Selection,
    project: &Project,
) -> Vec<String> {
    let is_readable = |path: &PathBuf| readable_language(path, selection, project).is_ok();
    if files.iter().any(is_readable) {
        return Vec::new();
    }
    if selection.paths.is_empty() {
        return vec!["nothing was read: no file to read in the current directory".to_string()];
    }
    let existing: Vec<&PathBuf> = selection
        .paths
        .iter()
        .filter(|path| path.exists())
        .collect();
    let mut reasons: Vec<String> = existing
        .iter()
        .take(SHOWN_PATHS)
        .map(|path| {
            let reason = reason_to_skip(path, files, selection, project);
            format!("{}: not read: {reason}", path.display())
        })
        .collect();
    if existing.len() > SHOWN_PATHS {
        let more = existing.len() - SHOWN_PATHS;
        reasons.push(format!("{more} more not read"));
    }
    reasons
}

fn reason_to_skip(
    path: &Path,
    files: &[PathBuf],
    selection: &Selection,
    project: &Project,
) -> &'static str {
    if path.is_dir() {
        return if path.is_symlink() {
            "it is a symbolic link to a directory"
        } else {
            "no file to read in this directory"
        };
    }
    let name = [path.to_path_buf()];
    files
        .iter()
        .find(|file| is_named(file, &name))
        .map_or("git ignores it", |file| {
            readable_language(file, selection, project)
                .err()
                .unwrap_or_default()
        })
}

fn in_parallel<T: Sync, R: Send + Sync>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let threads = thread::available_parallelism().map_or(1, NonZero::get);
    let slots: Vec<(&T, OnceLock<R>)> = items.iter().map(|item| (item, OnceLock::new())).collect();
    let next = AtomicUsize::new(0);
    let take = || slots.get(next.fetch_add(1, Ordering::Relaxed));
    thread::scope(|scope| {
        for _ in 0..threads.min(slots.len()) {
            thread::Builder::new()
                .stack_size(RECURSIVE_PARSER_STACK_SIZE)
                .spawn_scoped(scope, || {
                    while let Some((item, result)) = take() {
                        let _ = result.set(work(item));
                    }
                })
                .expect("the system can start a thread");
        }
    });
    slots
        .into_iter()
        .map(|(_, result)| result.into_inner().expect("a thread took every item"))
        .collect()
}

fn load(candidate: &Candidate) -> (Option<Source>, Option<ReadError>) {
    let Candidate {
        path,
        from_base,
        language,
        wanted,
    } = candidate;
    let text = match fs::read_to_string(path) {
        Ok(text) => without_bom(text),
        Err(error) => return (None, Some(ReadError::new(path, ErrorKind::Read, error))),
    };
    if *language == Language::Yaml && yaml::is_too_deep(&text) {
        let message = "nested too deeply to read";
        return (None, Some(ReadError::new(path, ErrorKind::Read, message)));
    }
    let extraction = extract(&text, *language);
    let error = extraction.syntax_error.then(|| {
        let mut lines = unread_lines(&text, *language, &extraction.comments);
        lines.retain(|line| wanted.touch(*line, *line));
        ReadError::syntax(path, lines)
    });
    let source = Source {
        path: path.clone(),
        from_base: from_base.clone(),
        language: *language,
        text,
        comments: extraction.comments,
        wanted: wanted.clone(),
    };
    (Some(source), error)
}

fn check(args: &CheckArgs, config: Option<&Path>) -> Result<u8, Failure> {
    let project = Project::open(config)?;
    let input = read(&args.selection, &project)?;
    let mut found: Vec<Located<Violation>> = Vec::new();
    for source in &input.sources {
        let settings = project.settings.for_path(&source.from_base);
        let violations = rules::check(&source.text, source.language, &source.comments, &settings);
        found.extend(source.locate(violations, |violation| (violation.line, violation.end_line)));
    }
    let output: String = match args.format {
        CheckFormat::Json => {
            let report = CheckReport {
                violations: &found,
                errors: &input.errors,
            };
            serde_json::to_string_pretty(&report)? + "\n"
        }
        CheckFormat::Text => found
            .iter()
            .map(|Located { path, item }| {
                format!(
                    "{path}:{}:{}: {} [{}]\n",
                    item.line, item.column, item.message, item.rule
                )
            })
            .collect(),
        CheckFormat::Github => found
            .iter()
            .map(|Located { path, item }| {
                format!(
                    "::error file={},line={},col={},title=comment-lint/{}::{}\n",
                    escape_property(path),
                    item.line,
                    item.column,
                    item.rule,
                    escape_data(&item.message)
                )
            })
            .chain(input.errors.iter().map(|error| {
                format!(
                    "::{} file={}{},title=comment-lint::{}\n",
                    match error.kind {
                        ErrorKind::Syntax => "warning",
                        ErrorKind::Unread | ErrorKind::Read => "error",
                    },
                    escape_property(&error.path),
                    error
                        .lines
                        .first()
                        .map_or(String::new(), |line| format!(",line={line}")),
                    escape_data(&error.message)
                )
            }))
            .collect(),
    };
    emit(&output)?;
    if !found.is_empty() {
        warn(format_args!("{} violation(s)", found.len()));
    }
    Ok(if !input.is_complete() {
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
    let input = read(&args.selection, &project)?;
    let complete = input.is_complete();
    let mut found: Vec<Located<Comment>> = Vec::new();
    for source in &input.sources {
        let settings = project.settings.for_path(&source.from_base);
        let comments = rules::list(
            &source.text,
            source.language,
            &source.comments,
            &settings,
            args.all,
        );
        found.extend(source.locate(comments, |comment| (comment.line, comment.end_line)));
    }
    let output: String = match args.format {
        ListFormat::Json => {
            let report = ListReport {
                comments: &found,
                errors: &input.errors,
            };
            serde_json::to_string_pretty(&report)? + "\n"
        }
        ListFormat::Text => found
            .iter()
            .map(|Located { path, item }| {
                format!("{path}:{}: {}\n", item.line, item.text.replace('\n', " "))
            })
            .collect(),
    };
    emit(&output)?;
    Ok(if complete { 0 } else { FAILED })
}

fn explain(args: &ExplainArgs) -> Result<u8, Failure> {
    let Some(id) = &args.rule else {
        let output: String = RULES
            .iter()
            .map(|rule| format!("{:<18}{}\n", rule.id, rule.summary))
            .collect();
        emit(&output)?;
        return Ok(0);
    };
    let rule = RULES
        .iter()
        .find(|rule| rule.id == id)
        .ok_or_else(|| format!("unknown rule: {id}"))?;
    emit(&format!(
        "{}\n\n{}\n\n{}\n",
        rule.id, rule.summary, rule.detail
    ))?;
    Ok(0)
}
