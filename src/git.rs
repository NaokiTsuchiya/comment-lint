use std::collections::HashMap;
use std::ffi::OsStr;
use std::fmt;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

#[cfg(kani)]
mod proofs;

#[derive(Debug)]
pub struct GitError(String);

impl fmt::Display for GitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for GitError {}

fn git<I, S>(args: I) -> Result<String, GitError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    git_in(Path::new("."), args).map(|output| text(&output))
}

fn text(output: &[u8]) -> String {
    String::from_utf8_lossy(output).into_owned()
}

fn git_in<I, S>(directory: &Path, args: I) -> Result<Vec<u8>, GitError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let output = Command::new("git")
        .current_dir(directory)
        .args(args)
        .output()
        .map_err(|error| GitError(format!("failed to run git: {error}")))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(GitError(format!("git failed: {}", stderr.trim())));
    }
    Ok(output.stdout)
}

fn nul_separated(output: &[u8]) -> impl Iterator<Item = PathBuf> + '_ {
    output
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(path_from_bytes)
}

#[cfg(unix)]
fn path_from_bytes(bytes: &[u8]) -> PathBuf {
    <OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(bytes).into()
}

#[cfg(not(unix))]
fn path_from_bytes(bytes: &[u8]) -> PathBuf {
    text(bytes).into()
}

#[derive(Debug)]
pub struct Location(PathBuf);

impl Location {
    pub fn current() -> Result<Self, GitError> {
        let output = git(["rev-parse", "--show-prefix"])?;
        Ok(Self(output.trim_end_matches('\n').into()))
    }

    pub fn ancestors(&self) -> impl Iterator<Item = (PathBuf, &Path)> {
        self.0
            .ancestors()
            .enumerate()
            .map(|(depth, directory)| (parents(depth), directory))
    }

    pub fn path_from_root(&self, path: &Path) -> PathBuf {
        let mut resolved = PathBuf::new();
        for component in self.0.join(path).components() {
            match component {
                Component::ParentDir => {
                    resolved.pop();
                }
                other => resolved.push(other),
            }
        }
        resolved
    }

    fn root(&self) -> PathBuf {
        Path::new(".").join(parents(self.0.components().count()))
    }
}

fn parents(count: usize) -> PathBuf {
    std::iter::repeat_n("..", count).collect()
}

pub fn relative_to(path: &Path, base: &Path) -> PathBuf {
    let shared = path
        .components()
        .zip(base.components())
        .take_while(|(left, right)| left == right)
        .count();
    parents(base.components().count() - shared)
        .components()
        .chain(path.components().skip(shared))
        .collect()
}

pub fn list_files(paths: &[PathBuf]) -> Result<Vec<PathBuf>, GitError> {
    let mut args: Vec<&OsStr> = [
        "--literal-pathspecs",
        "ls-files",
        "-z",
        "--cached",
        "--others",
        "--exclude-standard",
        "--",
    ]
    .iter()
    .map(OsStr::new)
    .collect();
    args.extend(paths.iter().map(|path| path.as_os_str()));
    let mut files: Vec<PathBuf> = nul_separated(&git_in(Path::new("."), args)?).collect();
    files.sort();
    files.dedup();
    Ok(files)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lines {
    All,
    Ranges(Vec<(usize, usize)>),
}

impl Lines {
    pub fn touch(&self, first: usize, last: usize) -> bool {
        match self {
            Self::All => true,
            Self::Ranges(ranges) => ranges
                .iter()
                .any(|&(start, end)| start <= last && first <= end),
        }
    }
}

// the diff is read as text, so a name that is not UTF-8 is looked up as text too
fn as_text(path: &Path) -> PathBuf {
    path.to_string_lossy().into_owned().into()
}

#[derive(Debug, Default)]
pub struct Added(HashMap<PathBuf, Lines>);

impl Added {
    pub fn since(reference: &str, location: &Location) -> Result<Self, GitError> {
        let commit = format!("{reference}^{{commit}}");
        git([
            "rev-parse",
            "--verify",
            "--quiet",
            "--end-of-options",
            &commit,
        ])
        .map_err(|_| GitError(format!("unknown revision: {reference}")))?;
        let base = git(["merge-base", "HEAD", reference])
            .map(|output| output.trim().to_string())
            .unwrap_or_else(|_| reference.to_string());
        let root = location.root();
        let arguments = [
            "-c",
            "core.quotePath=false",
            "diff",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            "--text",
            "--inter-hunk-context=0",
            "--relative",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            "-U0",
            &base,
            "--",
        ];
        let diff = git_in(&root, arguments)?;
        let mut files: HashMap<PathBuf, Lines> = parse_added(&text(&diff))
            .into_iter()
            .map(|(path, ranges)| (path, Lines::Ranges(ranges)))
            .collect();
        let untracked = git_in(&root, ["ls-files", "-z", "--others", "--exclude-standard"])?;
        files.extend(nul_separated(&untracked).map(|path| (as_text(&path), Lines::All)));
        Ok(Self(files))
    }

    pub fn lines(&self, path: &Path) -> Option<&Lines> {
        self.0.get(&as_text(path))
    }
}

pub fn parse_added(diff: &str) -> HashMap<PathBuf, Vec<(usize, usize)>> {
    let mut added: HashMap<PathBuf, Vec<(usize, usize)>> = HashMap::new();
    let mut current: Option<PathBuf> = None;
    let mut open: Option<Hunk> = None;
    for line in diff.lines() {
        if let Some(hunk) = open.as_mut().filter(|hunk| hunk.left > 0) {
            if let (Some(number), Some(path)) = (hunk.read(line.bytes().next()), &current) {
                extend(added.entry(path.clone()).or_default(), number);
            }
        } else if line.starts_with("diff --git ") {
            current = None;
        } else if let Some(name) = line.strip_prefix("+++ ") {
            current = destination(name);
        } else if line.starts_with("@@ -") {
            open = hunk(line);
        }
    }
    added
}

struct Hunk {
    left: usize,
    number: usize,
}

impl Hunk {
    fn new(start: usize, count: usize) -> Option<Self> {
        start.checked_add(count)?;
        Some(Self {
            left: count,
            number: start,
        })
    }

    fn read(&mut self, first: Option<u8>) -> Option<usize> {
        if let Some(b'-' | b'\\') = first {
            return None;
        }
        let number = self.number;
        self.left -= 1;
        self.number += 1;
        (first == Some(b'+')).then_some(number)
    }
}

fn extend(ranges: &mut Vec<(usize, usize)>, number: usize) {
    match ranges.last_mut() {
        Some(last) if last.1 + 1 == number => last.1 = number,
        _ => ranges.push((number, number)),
    }
}

fn destination(name: &str) -> Option<PathBuf> {
    let name = name.strip_suffix('\t').unwrap_or(name);
    let name = match name
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
    {
        Some(quoted) => unquote(quoted)?,
        None => name.to_string(),
    };
    name.strip_prefix("b/").map(PathBuf::from)
}

fn unquote(quoted: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(quoted.len());
    let mut rest = quoted.bytes();
    while let Some(byte) = rest.next() {
        if byte != b'\\' {
            bytes.push(byte);
            continue;
        }
        bytes.push(match rest.next()? {
            b'a' => 0x07,
            b'b' => 0x08,
            b'f' => 0x0c,
            b'n' => b'\n',
            b'r' => b'\r',
            b't' => b'\t',
            b'v' => 0x0b,
            first @ b'0'..=b'7' => octal([first, rest.next()?, rest.next()?])?,
            literal => literal,
        });
    }
    String::from_utf8(bytes).ok()
}

fn octal(digits: [u8; 3]) -> Option<u8> {
    digits.iter().try_fold(0u8, |value, digit| match digit {
        b'0'..=b'7' => value.checked_mul(8)?.checked_add(digit - b'0'),
        _ => None,
    })
}

fn hunk(line: &str) -> Option<Hunk> {
    let rest = line.strip_prefix("@@ -")?;
    let (_, rest) = rest.split_once(" +")?;
    let (new, _) = rest.split_once(" @@")?;
    let (start, count) = range(new)?;
    Hunk::new(start, count)
}

fn range(text: &str) -> Option<(usize, usize)> {
    match text.split_once(',') {
        Some((start, count)) => Some((start.parse().ok()?, count.parse().ok()?)),
        None => Some((text.parse().ok()?, 1)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ranges(diff: &str, path: &str) -> Vec<(usize, usize)> {
        parse_added(diff)
            .remove(Path::new(path))
            .unwrap_or_default()
    }

    #[test]
    fn locations_resolve_against_the_root() {
        let location = Location("app/pkg/".into());
        assert_eq!(location.root(), Path::new("./../.."));
        assert_eq!(
            location.path_from_root(Path::new("a.ts")),
            Path::new("app/pkg/a.ts")
        );
        assert_eq!(
            location.path_from_root(Path::new("../b/a.ts")),
            Path::new("app/b/a.ts")
        );
        assert_eq!(
            location.path_from_root(Path::new("../../a.ts")),
            Path::new("a.ts")
        );
        assert_eq!(Location(PathBuf::new()).root(), Path::new("."));
    }

    #[test]
    fn relative_paths_climb_out_of_the_base() {
        let relative = |path: &str, base: &str| relative_to(Path::new(path), Path::new(base));
        assert_eq!(relative("a/b.ts", ""), Path::new("a/b.ts"));
        assert_eq!(relative("a/b.ts", "a"), Path::new("b.ts"));
        assert_eq!(relative("a/b.ts", "a/c/d"), Path::new("../../b.ts"));
        assert_eq!(relative("ab/c.ts", "a"), Path::new("../ab/c.ts"));
    }

    #[test]
    fn collects_added_ranges_per_file() {
        let diff = "\
diff --git a/a.ts b/a.ts
index 1..2 100644
--- a/a.ts
+++ b/a.ts
@@ -3 +3,2 @@ fn
-old
+new
+more
@@ -10,0 +12 @@
+one
diff --git a/b.yml b/b.yml
--- a/b.yml
+++ b/b.yml
@@ -5,2 +4,0 @@
-gone
-gone
";
        assert_eq!(ranges(diff, "a.ts"), [(3, 4), (12, 12)]);
        assert_eq!(ranges(diff, "b.yml"), []);
    }

    #[test]
    fn body_lines_that_look_like_headers_stay_in_the_hunk() {
        let diff = "\
diff --git a/a.ts b/a.ts
--- a/a.ts
+++ b/a.ts
@@ -1,2 +1,2 @@
--- a/old.ts
-@@ -9 +9 @@
+++ b/other.ts
+@@ -7 +7 @@
\\ No newline at end of file
@@ -8,0 +9 @@
+x
";
        let added = parse_added(diff);
        assert_eq!(added.len(), 1);
        assert_eq!(added[Path::new("a.ts")], [(1, 2), (9, 9)]);
    }

    #[test]
    fn context_lines_are_not_added_lines() {
        let diff = "\
diff --git a/a.toml b/a.toml
--- a/a.toml
+++ b/a.toml
@@ -18,5 +18,6 @@ k17 = 17
-k18 = 18
+k18 = 1818
 k19 = 19

 k21 = 21
-k22 = 22
+k22 = 2222
+k23 = 23
@@ -30 +31,2 @@
-old
\\ No newline at end of file
+new
+more
diff --git a/b.toml b/b.toml
--- a/b.toml
+++ b/b.toml
@@ -1,0 +2 @@
+y
";
        let added = parse_added(diff);
        assert_eq!(added.len(), 2);
        assert_eq!(added[Path::new("a.toml")], [(18, 18), (22, 23), (31, 32)]);
        assert_eq!(added[Path::new("b.toml")], [(2, 2)]);
    }

    #[test]
    fn hunks_past_the_last_line_number_are_ignored() {
        let last = usize::MAX;
        let diff = |start: usize| format!("+++ b/a.ts\n@@ -0,0 +{start} @@\n+x\n");
        assert_eq!(ranges(&diff(last), "a.ts"), []);
        assert_eq!(ranges(&diff(last - 1), "a.ts"), [(last - 1, last - 1)]);
    }

    #[test]
    fn skips_deleted_files() {
        let diff = "\
diff --git a/a.ts b/a.ts
deleted file mode 100644
--- a/a.ts
+++ /dev/null
@@ -1 +0,0 @@
-x
";
        assert!(parse_added(diff).is_empty());
    }

    #[test]
    fn reads_names_with_spaces_and_quotes() {
        let diff = "\
diff --git a/my file.ts b/my file.ts
--- a/my file.ts\t
+++ b/my file.ts\t
@@ -0,0 +1 @@
+x
diff --git \"a/q\\\"uote\\t.ts\" \"b/q\\\"uote\\t.ts\"
--- \"a/q\\\"uote\\t.ts\"
+++ \"b/q\\\"uote\\t.ts\"
@@ -0,0 +1 @@
+x
diff --git \"a/\\343\\201\\202.ts\" \"b/\\343\\201\\202.ts\"
--- \"a/\\343\\201\\202.ts\"
+++ \"b/\\343\\201\\202.ts\"
@@ -0,0 +2 @@
+x
";
        assert_eq!(ranges(diff, "my file.ts"), [(1, 1)]);
        assert_eq!(ranges(diff, "q\"uote\t.ts"), [(1, 1)]);
        assert_eq!(ranges(diff, "あ.ts"), [(2, 2)]);
    }

    #[test]
    fn unquotes_every_escape_git_writes() {
        assert_eq!(
            unquote(r#"\a\b\t\n\v\f\r\"\\\001\177"#).as_deref(),
            Some("\x07\x08\t\n\x0b\x0c\r\"\\\x01\x7f")
        );
        assert_eq!(unquote(r"\"), None);
        assert_eq!(unquote(r"\01"), None);
        assert_eq!(unquote(r"\399"), None);
        assert_eq!(unquote(r"\400"), None);
    }
}
