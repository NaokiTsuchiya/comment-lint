use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;
use tempfile::TempDir;

struct Repo {
    root: TempDir,
}

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

impl Repo {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("repo")).unwrap();
        fs::write(root.path().join("gitconfig"), "").unwrap();
        let repo = Self { root };
        repo.git(&["init", "-q", "-b", "main"]);
        repo
    }

    fn dir(&self) -> PathBuf {
        self.root.path().join("repo")
    }

    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command
            .current_dir(self.dir())
            .env("GIT_CONFIG_GLOBAL", self.root.path().join("gitconfig"))
            .env("GIT_CONFIG_NOSYSTEM", "1");
        command
    }

    fn git(&self, args: &[&str]) {
        let identity = [
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "core.autocrlf=false",
        ];
        let output = self
            .command("git")
            .args(identity)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn write(&self, name: &str, content: impl AsRef<[u8]>) -> &Self {
        let path = self.dir().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
        self
    }

    fn configure_git(&self, config: &str) -> &Self {
        fs::write(self.root.path().join("gitconfig"), config).unwrap();
        self
    }

    fn commit(&self) -> &Self {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", "commit"]);
        self
    }

    fn run(&self, args: &[&str]) -> Run {
        self.run_in(".", args)
    }

    fn run_in(&self, directory: &str, args: &[&str]) -> Run {
        let output = self
            .command(env!("CARGO_BIN_EXE_comment-lint"))
            .current_dir(self.dir().join(directory))
            .args(args)
            .output()
            .unwrap();
        Run {
            code: output.status.code().unwrap(),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    }
}

const HEADER: &str = "a comment at the top of a file, detached from code, is not allowed";
const BLOCK: &str = "block comments are not allowed";
const TRAILING: &str =
    "a trailing comment is allowed only right after a string, number or date literal";

#[test]
fn check_passes_on_a_clean_tree() {
    let repo = Repo::new();
    repo.write("a.toml", "x = 1 # note\n");
    let run = repo.run(&["check"]);
    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr.as_str()),
        (0, "", "")
    );
}

#[test]
fn check_reports_violations_as_text_and_exits_with_one() {
    let repo = Repo::new();
    repo.write("a.toml", "# header\n\nx = 1\n")
        .write("sub/b.ts", "a(); /* b */\n");
    let run = repo.run(&["check"]);
    assert_eq!(run.code, 1);
    assert_eq!(
        run.stdout,
        format!("a.toml:1:1: {HEADER} [file-header]\nsub/b.ts:1:6: {BLOCK} [block-comment]\n")
    );
    assert_eq!(run.stderr, "comment-lint: 2 violation(s)\n");
}

#[test]
fn check_prints_json() {
    let repo = Repo::new();
    repo.write("a.toml", "x = [1] # note\n")
        .write("empty.toml", "");
    let run = repo.run(&["check", "--format", "json"]);
    assert_eq!(run.code, 1);
    let expected = serde_json::json!({
        "violations": [{
            "path": "a.toml",
            "line": 1,
            "end_line": 1,
            "column": 9,
            "rule": "trailing-note",
            "message": TRAILING
        }],
        "errors": []
    });
    assert_eq!(
        serde_json::from_str::<Value>(&run.stdout).unwrap(),
        expected
    );
    assert_eq!(
        repo.run(&["check", "--format", "json", "empty.toml"])
            .stdout,
        "{\n  \"violations\": [],\n  \"errors\": []\n}\n"
    );
}

#[test]
fn check_prints_escaped_github_annotations() {
    let repo = Repo::new();
    repo.write("a,b.toml", "# header\n\nx = 1\n").write(
        "comment-lint.toml",
        "[rules.file-header]\nmessage = \"100% no\\r\\nheaders\"\n",
    );
    let run = repo.run(&["check", "--format", "github"]);
    assert_eq!(run.code, 1);
    assert_eq!(
        run.stdout,
        "::error file=a%2Cb.toml,line=1,col=1,title=comment-lint/file-header::100%25 no%0D%0Aheaders\n"
    );
}

#[test]
fn config_is_found_in_the_current_directory_or_given_explicitly() {
    let repo = Repo::new();
    repo.write("a.ts", "a();\n/* b */\n// 1\n// 2\n// 3\nc();\n");
    assert_eq!(repo.run(&["check"]).stdout.lines().count(), 2);

    repo.write(
        ".comment-lint.toml",
        "[rules.block-comment]\nenabled = false\n",
    );
    let run = repo.run(&["check"]);
    assert_eq!(
        run.stdout,
        "a.ts:3:1: comments are limited to 2 lines [max-lines]\n"
    );

    repo.write("comment-lint.toml", "[rules.max-lines]\nenabled = false\n");
    let run = repo.run(&["check"]);
    assert_eq!(run.stdout, format!("a.ts:2:1: {BLOCK} [block-comment]\n"));

    repo.write(
        "other/config.toml",
        "[rules.max-lines]\nmax = 3\n[rules.block-comment]\nenabled = false\n",
    );
    let run = repo.run(&["check", "--config", "other/config.toml"]);
    assert_eq!((run.code, run.stdout.as_str()), (0, ""));
    let run = repo.run(&["--config", "other/config.toml", "check"]);
    assert_eq!((run.code, run.stdout.as_str()), (0, ""));
}

#[test]
fn config_is_searched_up_to_the_repository_root() {
    let repo = Repo::new();
    let source = "a();\n// 1\n// 2\n// 3\nb();\n";
    fs::write(
        repo.root.path().join("comment-lint.toml"),
        "[rules.max-lines]\nenabled = false\n",
    )
    .unwrap();
    repo.write("app/pkg/a.ts", source)
        .write("app/gen/a.ts", source)
        .write("gen/a.ts", source);
    let reported = |directory: &str, args: &[&str]| -> Vec<String> {
        let run = repo.run_in(directory, args);
        assert_eq!(
            run.code,
            i32::from(!run.stdout.is_empty()),
            "{}",
            run.stderr
        );
        run.stdout
            .lines()
            .map(|line| line.split(':').next().unwrap().to_string())
            .collect()
    };
    assert_eq!(reported("app/pkg", &["check"]), ["a.ts"]);

    repo.write(
        "comment-lint.toml",
        "exclude = ['app/gen/**', 'app/pkg/**']\n",
    );
    assert_eq!(reported(".", &["check"]), ["gen/a.ts"]);
    assert_eq!(reported("app/pkg", &["check", "../.."]), ["../../gen/a.ts"]);

    repo.write("app/.comment-lint.toml", "exclude = ['gen/**']\n");
    assert_eq!(reported("app", &["check"]), ["pkg/a.ts"]);
    assert_eq!(
        reported("app/pkg", &["check", "../.."]),
        ["../../gen/a.ts", "a.ts"]
    );
    assert_eq!(reported(".", &["check"]), ["gen/a.ts"]);

    let explicit = ["check", "--config", "../.comment-lint.toml", "../.."];
    assert_eq!(reported("app/pkg", &explicit), ["../gen/a.ts", "a.ts"]);
}

#[test]
fn changed_since_sees_files_outside_the_current_directory() {
    let repo = Repo::new();
    repo.write("app/a.toml", "x = 1\n")
        .write("src/b.toml", "x = 1\n")
        .commit();
    repo.write("app/a.toml", "# new\n\nx = 1\n")
        .write("app/new.toml", "# new\n\nx = 1\n");
    let run = repo.run_in("src", &["check", "--changed-since", "HEAD", ".."]);
    assert_eq!(
        run.stdout,
        format!(
            "../app/a.toml:1:1: {HEADER} [file-header]\n../app/new.toml:1:1: {HEADER} [file-header]\n"
        )
    );
    let run = repo.run_in("src", &["check", "--changed-since", "HEAD"]);
    assert_eq!((run.code, run.stdout.as_str()), (0, ""));
}

#[test]
fn config_errors_exit_with_two() {
    let repo = Repo::new();
    repo.write("a.toml", "x = 1\n");

    let run = repo.run(&["check", "--config", "missing.toml"]);
    assert_eq!((run.code, run.stdout.as_str()), (2, ""));
    assert!(
        run.stderr.starts_with("comment-lint: missing.toml: "),
        "{}",
        run.stderr
    );

    repo.write("bad.toml", "unknown = 1\n");
    let run = repo.run(&["check", "--config", "bad.toml"]);
    assert_eq!(run.code, 2);
    assert!(
        run.stderr.starts_with("comment-lint: bad.toml: "),
        "{}",
        run.stderr
    );
    assert!(
        run.stderr.contains("unknown field `unknown`"),
        "{}",
        run.stderr
    );

    repo.write("regex.toml", "[rules.required-pattern]\npattern = '('\n");
    let run = repo.run(&["list", "--config", "regex.toml"]);
    assert_eq!(run.code, 2);
    assert!(
        run.stderr
            .starts_with("comment-lint: rules.required-pattern.pattern: "),
        "{}",
        run.stderr
    );
}

#[test]
fn files_come_from_git_and_exclude_patterns() {
    let repo = Repo::new();
    repo.write("tracked.toml", "# tracked\n\nx = 1\n")
        .write("gone.toml", "# gone\n\nx = 1\n")
        .write(".gitignore", "ignored.toml\n")
        .commit();
    fs::remove_file(repo.dir().join("gone.toml")).unwrap();
    repo.write("untracked.toml", "# untracked\n\nx = 1\n")
        .write("ignored.toml", "# ignored\n\nx = 1\n")
        .write("gen/a.toml", "# generated\n\nx = 1\n")
        .write("deep/.terraform.lock.hcl", "# generated\n\nx = 1\n")
        .write("notes.md", "<!-- note -->\n")
        .write("main.go", "// header\n\nfn main() {}\n")
        .write(
            "comment-lint.toml",
            "exclude = ['gen/**', '**/.terraform.lock.hcl']\n",
        );
    let run = repo.run(&["check"]);
    assert_eq!(run.code, 1);
    assert_eq!(
        run.stdout,
        format!(
            "tracked.toml:1:1: {HEADER} [file-header]\nuntracked.toml:1:1: {HEADER} [file-header]\n"
        )
    );
}

#[test]
fn paths_limit_the_files() {
    let repo = Repo::new();
    repo.write("a.toml", "# a\n\nx = 1\n")
        .write("sub/b.toml", "# b\n\nx = 1\n")
        .write("sub/deep/c.yml", "# c\n\nx: 1\n");
    assert_eq!(repo.run(&["check"]).stdout.lines().count(), 3);
    let run = repo.run(&["check", "sub"]);
    assert_eq!(
        run.stdout,
        format!(
            "sub/b.toml:1:1: {HEADER} [file-header]\nsub/deep/c.yml:1:1: {HEADER} [file-header]\n"
        )
    );
    let run = repo.run(&["check", "a.toml", "./sub/deep/c.yml", "a.toml"]);
    assert_eq!(
        run.stdout,
        format!("a.toml:1:1: {HEADER} [file-header]\nsub/deep/c.yml:1:1: {HEADER} [file-header]\n")
    );
}

#[cfg(unix)]
#[test]
fn symbolic_links_are_read_only_when_named() {
    use std::os::unix::fs::symlink;

    let repo = Repo::new();
    repo.write("sub/a.toml", "# header\n\nx = 1\n");
    symlink("a.toml", repo.dir().join("sub/link.toml")).unwrap();
    let target = format!("sub/a.toml:1:1: {HEADER} [file-header]\n");
    let link = format!("sub/link.toml:1:1: {HEADER} [file-header]\n");
    for paths in [vec![], vec!["."], vec!["sub"], vec!["sub/a.toml"]] {
        let run = repo.run(&[vec!["check"], paths].concat());
        assert_eq!((run.code, run.stdout), (1, target.clone()));
    }
    let absolute = repo.dir().join("sub/link.toml");
    for name in [
        "sub/link.toml",
        "./sub/../sub/link.toml",
        absolute.to_str().unwrap(),
    ] {
        assert_eq!(repo.run(&["check", name]).stdout, link, "{name}");
    }
    let run = repo.run(&["check", "sub", "sub/link.toml"]);
    assert_eq!(run.stdout, target + &link);
}

#[test]
fn paths_are_names_not_patterns() {
    let repo = Repo::new();
    repo.write("app/[id]/a.toml", "# a\n\nx = 1\n")
        .write("app/i/a.toml", "# b\n\nx = 1\n");
    let run = repo.run(&["check", "app/[id]/a.toml"]);
    assert_eq!(run.code, 1);
    assert_eq!(
        run.stdout,
        format!("app/[id]/a.toml:1:1: {HEADER} [file-header]\n")
    );
    let run = repo.run(&["check", "app/*/a.toml"]);
    assert_eq!(run.code, 2);
    assert_eq!(run.stdout, "");
}

#[cfg(unix)]
#[test]
fn a_leading_colon_is_part_of_the_name() {
    let repo = Repo::new();
    repo.write(":odd.toml", "# a\n\nx = 1\n");
    let run = repo.run(&["check", ":odd.toml"]);
    assert_eq!(run.code, 1);
    assert_eq!(
        run.stdout,
        format!(":odd.toml:1:1: {HEADER} [file-header]\n")
    );
}

#[test]
fn missing_paths_fail_after_the_others_are_read() {
    let repo = Repo::new();
    repo.write("a.toml", "# a\n\nx = 1\n")
        .write("notes.txt", "text\n");
    for command in ["check", "list"] {
        let run = repo.run(&[command, "missing.toml", "a.toml"]);
        assert_eq!(run.code, 2);
        assert!(run.stdout.starts_with("a.toml:1:"));
        assert!(run.stderr.contains("comment-lint: missing.toml: "));
        assert_eq!(repo.run(&[command, "missing.toml"]).code, 2);
        assert_eq!(repo.run(&[command, "notes.txt"]).code, 0);
    }
}

#[test]
fn changed_since_keeps_comments_on_added_lines() {
    let repo = Repo::new();
    repo.write("old.toml", "# old header\n\nx = 1\n")
        .write("grown.toml", "x = 1\n# a\n# b\ny = 2\n")
        .write("edited.toml", "x = 1\ny = [1] # kept\nz = 3\n")
        .commit();
    repo.git(&["switch", "-q", "-c", "topic"]);
    repo.write("grown.toml", "x = 1\n# a\n# b\n# c\ny = 2\n")
        .write("edited.toml", "x = 1\ny = [1] # kept\nz = [3] # added\n")
        .commit();
    repo.git(&["switch", "-q", "main"]);
    repo.write("main-only.toml", "# main header\n\nx = 1\n")
        .commit();
    repo.git(&["switch", "-q", "topic"]);
    repo.write("new.toml", "# new header\n\nx = 1\n");

    assert_eq!(repo.run(&["check"]).stdout.lines().count(), 5);
    let run = repo.run(&["check", "--changed-since", "main"]);
    assert_eq!(run.code, 1);
    assert_eq!(
        run.stdout,
        format!(
            "edited.toml:3:9: {TRAILING} [trailing-note]\ngrown.toml:2:1: comments are limited to 2 lines [max-lines]\nnew.toml:1:1: {HEADER} [file-header]\n"
        )
    );
    let run = repo.run(&["list", "--changed-since", "main"]);
    assert_eq!(
        run.stdout,
        "edited.toml:3: added\ngrown.toml:2: a b c\nnew.toml:1: new header\n"
    );

    let run = repo.run(&["check", "--changed-since", "HEAD"]);
    assert_eq!(
        run.stdout,
        format!("new.toml:1:1: {HEADER} [file-header]\n")
    );

    let run = repo.run(&["check", "--changed-since", "HEAD", "./new.toml"]);
    assert_eq!(
        run.stdout,
        format!("new.toml:1:1: {HEADER} [file-header]\n")
    );
    let absolute = repo.dir().join("new.toml");
    let run = repo.run(&[
        "list",
        "--changed-since",
        "HEAD",
        absolute.to_str().unwrap(),
    ]);
    assert_eq!(run.stdout.lines().count(), 1);
}

#[derive(Clone, Copy)]
enum Edit {
    Keep,
    Change,
    Delete,
    Insert,
}

impl Edit {
    fn apply(self, number: usize) -> Vec<usize> {
        match self {
            Self::Keep => vec![number],
            Self::Change => vec![number + 10],
            Self::Delete => vec![],
            Self::Insert => vec![number, number + 10],
        }
    }
}

fn numbered_lines(numbers: &[usize], final_newline: bool) -> Vec<String> {
    let mut lines: Vec<String> = numbers
        .iter()
        .map(|number| format!("-- = {number} # {number}\n"))
        .collect();
    if let Some(last) = lines.last_mut().filter(|_| !final_newline) {
        last.pop();
    }
    lines
}

#[test]
fn changed_since_agrees_with_git_on_every_short_edit() {
    const LINES: u32 = 4;
    let edits = [Edit::Keep, Edit::Change, Edit::Delete, Edit::Insert];
    let numbers: Vec<usize> = (1..=LINES as usize).collect();
    let mut old_files = Vec::new();
    let mut new_files = Vec::new();
    let mut expected = Vec::new();
    for script in 0..edits.len().pow(LINES) {
        let edited: Vec<usize> = (0..LINES)
            .flat_map(|line| {
                let edit = edits[script / edits.len().pow(line) % edits.len()];
                edit.apply(numbers[line as usize])
            })
            .collect();
        for (variant, newlines) in [(true, true), (true, false), (false, true), (false, false)]
            .into_iter()
            .enumerate()
        {
            let name = format!("{script:03}-{variant}.toml");
            let old = numbered_lines(&numbers, newlines.0);
            let new = numbered_lines(&edited, newlines.1);
            for (index, line) in new.iter().enumerate() {
                if !old.contains(line) {
                    expected.push(format!("{name}:{}:{}", index + 1, edited[index]));
                }
            }
            old_files.push((name.clone(), old.concat()));
            new_files.push((name, new.concat()));
        }
    }
    let repo = Repo::new();
    for (name, content) in &old_files {
        repo.write(name, content);
    }
    repo.commit();
    for (name, content) in &new_files {
        repo.write(name, content);
    }
    let run = repo.run(&[
        "list",
        "--all",
        "--format",
        "json",
        "--changed-since",
        "HEAD",
    ]);
    assert_eq!((run.code, run.stderr.as_str()), (0, ""));
    let report: Value = serde_json::from_str(&run.stdout).unwrap();
    let found: Vec<String> = report["comments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| {
            let (path, text) = (&item["path"], &item["text"]);
            format!(
                "{}:{}:{}",
                path.as_str().unwrap(),
                number(item, "line"),
                text.as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(found, expected);
}

#[cfg(unix)]
#[test]
fn changed_since_finds_a_file_with_any_ascii_character_in_its_name() {
    let mut names: Vec<String> = (1..=127u8)
        .map(char::from)
        .filter(|character| *character != '/')
        .map(|character| format!("{}{character}.toml", character as u32))
        .collect();
    let repo = Repo::new();
    for name in &names {
        repo.write(name, "a = 1\n");
    }
    repo.commit();
    for name in &names {
        repo.write(name, "a = 1\nb = 2 # new\n");
    }
    let run = repo.run(&[
        "list",
        "--all",
        "--format",
        "json",
        "--changed-since",
        "HEAD",
    ]);
    let report: Value = serde_json::from_str(&run.stdout).unwrap();
    let mut found: Vec<&str> = report["comments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["path"].as_str().unwrap())
        .collect();
    found.sort_unstable();
    names.sort_unstable();
    assert_eq!(found, names);
}

#[test]
fn changed_since_reads_only_the_files_with_added_lines() {
    let repo = Repo::new();
    repo.write("broken.toml", "x = = 1\n")
        .write("edited.toml", "x = 1\n")
        .write("shrunk.toml", "x = 1\ny = = 2\n")
        .commit();
    repo.write("edited.toml", "x = 1\ny = = 2 # added\n")
        .write("shrunk.toml", "x = 1\n")
        .write("new.toml", "z = = 3\n");
    for command in ["check", "list"] {
        let run = repo.run(&[command, "--changed-since", "HEAD", "--format", "json"]);
        let report: Value = serde_json::from_str(&run.stdout).unwrap();
        let unread: Vec<&str> = report["errors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|error| error["path"].as_str().unwrap())
            .collect();
        assert_eq!(unread, ["edited.toml", "new.toml"], "{command}");
        assert_eq!(
            run.stderr,
            "comment-lint: edited.toml: syntax error, comments may be incomplete\ncomment-lint: new.toml: syntax error, comments may be incomplete\n"
        );
    }
    let run = repo.run(&["check", "--format", "json"]);
    let report: Value = serde_json::from_str(&run.stdout).unwrap();
    assert_eq!(report["errors"].as_array().unwrap().len(), 3);
}

#[test]
fn changed_since_ignores_the_diff_settings_of_the_user() {
    let repo = Repo::new();
    let lines = |changed: &[usize]| -> String {
        (1..=40)
            .map(|number| match number {
                20 => "k20 = [1] # kept\n".to_string(),
                _ if changed.contains(&number) => format!("k{number} = 0\n"),
                _ => format!("k{number} = {number}\n"),
            })
            .collect()
    };
    repo.write("a.toml", lines(&[]))
        .write("b.toml", "x = 1\n")
        .commit();
    repo.write("a.toml", lines(&[18, 23]))
        .write("b.toml", "x = 1\ny = [2] # added\n")
        .configure_git("[diff]\n\tinterHunkContext = 5\n\tnoprefix = true\n");
    let run = repo.run(&["check", "--changed-since", "HEAD"]);
    assert_eq!(
        run.stdout,
        format!("b.toml:2:9: {TRAILING} [trailing-note]\n")
    );
}

#[test]
fn changed_since_rejects_an_unknown_revision() {
    let repo = Repo::new();
    repo.write("a.toml", "x = 1\n").commit();
    let run = repo.run(&["check", "--changed-since", "no-such-ref"]);
    assert_eq!((run.code, run.stdout.as_str()), (2, ""));
    assert_eq!(run.stderr, "comment-lint: unknown revision: no-such-ref\n");
}

#[test]
fn changed_since_compares_with_the_revision_itself_without_a_merge_base() {
    let repo = Repo::new();
    repo.write("same.toml", "x = [1] # same\n")
        .write("edited.toml", "x = [1] # kept\n")
        .commit();
    repo.git(&["switch", "-q", "--orphan", "unrelated"]);
    repo.write("same.toml", "x = [1] # same\n")
        .write("edited.toml", "x = [1] # kept\ny = [2] # added\n")
        .commit();
    let run = repo.run(&["list", "--changed-since", "main"]);
    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr.as_str()),
        (0, "edited.toml:2: added\n", "")
    );
}

#[test]
fn list_leaves_out_directives_and_allowed_notes() {
    let repo = Repo::new();
    repo.write(
        "a.yml",
        "permissions:\n  contents: read # checkout\nsteps:\n  # renovate: datasource=npm\n  - run: make # build\n  # keep this\n  - x: 1\n",
    )
    .write("b.php", "<?php\n/**\n * @return int\n * @throws E\n */\nfunction f() {}\n")
    .write(
        "comment-lint.toml",
        "[[rules.trailing-note.allow]]\ncode = '^\\s*contents:\\s*read\\s*$'\n",
    );
    let run = repo.run(&["list"]);
    assert_eq!((run.code, run.stderr.as_str()), (0, ""));
    assert_eq!(
        run.stdout,
        "a.yml:5: build\na.yml:6: keep this\nb.php:2: @return int @throws E\n"
    );

    let run = repo.run(&["list", "--all", "a.yml"]);
    assert_eq!(
        run.stdout,
        "a.yml:2: checkout\na.yml:4: renovate: datasource=npm\na.yml:5: build\na.yml:6: keep this\n"
    );

    let run = repo.run(&["list", "--format", "json", "b.php"]);
    let expected = serde_json::json!({"comments": [{
        "path": "b.php",
        "line": 2,
        "end_line": 5,
        "column": 1,
        "kind": "doc",
        "trailing": false,
        "code": "",
        "text": "@return int\n@throws E"
    }], "errors": []});
    assert_eq!(
        serde_json::from_str::<Value>(&run.stdout).unwrap(),
        expected
    );
}

#[test]
fn list_joins_a_run_of_line_comments() {
    let repo = Repo::new();
    repo.write(
        "a.ts",
        "a();\n  // one,\n  // two.\nb(); // note\n// reason\n// @ts-expect-error\nc();\n/* block */\n// three\nd();\n",
    )
    .write("b.tsx", "const a = (\n  <p>\n    {/* one */}\n    {/* two */}\n  </p>\n);\n")
    .commit();
    let run = repo.run(&["list"]);
    assert_eq!((run.code, run.stderr.as_str()), (0, ""));
    assert_eq!(
        run.stdout,
        "a.ts:2: one, two.\na.ts:4: note\na.ts:5: reason\na.ts:8: block\na.ts:9: three\nb.tsx:3: one two\n"
    );
    assert_eq!(
        repo.run(&["list", "--all", "a.ts"]).stdout,
        "a.ts:2: one, two.\na.ts:4: note\na.ts:5: reason\na.ts:6: @ts-expect-error\na.ts:8: block\na.ts:9: three\n"
    );

    let run = repo.run(&["list", "--format", "json", "a.ts"]);
    let report = serde_json::from_str::<Value>(&run.stdout).unwrap();
    let expected = serde_json::json!({
        "path": "a.ts",
        "line": 2,
        "end_line": 3,
        "column": 3,
        "kind": "line",
        "trailing": false,
        "code": "  ",
        "text": "one,\ntwo."
    });
    assert_eq!(report["comments"][0], expected);

    repo.write(
        "a.ts",
        "a();\n  // one,\n  // two!\nb(); // note\n// reason\n// @ts-expect-error\nc();\n/* block */\n// three\nd();\n",
    );
    assert_eq!(
        repo.run(&["list", "--changed-since", "HEAD"]).stdout,
        "a.ts:2: one, two!\n"
    );
}

#[test]
fn overrides_switch_rules_off_by_path() {
    let repo = Repo::new();
    let source = "a(); /* b */\n";
    repo.write("a.ts", source)
        .write("app/a.ts", source)
        .write("app/gen/a.ts", source)
        .write("gen/a.ts", source)
        .write(
            "comment-lint.toml",
            "[[overrides]]\nfiles = ['app/gen/**']\ndisable = ['block-comment']\n",
        );
    let reported = |directory: &str, args: &[&str]| -> Vec<String> {
        repo.run_in(directory, args)
            .stdout
            .lines()
            .map(|line| line.split(':').next().unwrap().to_string())
            .collect()
    };
    assert_eq!(reported(".", &["check"]), ["a.ts", "app/a.ts", "gen/a.ts"]);
    assert_eq!(reported("app", &["check"]), ["a.ts"]);
    assert_eq!(reported("app", &["check", "gen/a.ts"]), [] as [&str; 0]);

    repo.write(
        "app/.comment-lint.toml",
        "[[overrides]]\nfiles = ['gen/**']\ndisable = ['block-comment']\n",
    );
    assert_eq!(reported("app", &["check"]), ["a.ts"]);
    assert_eq!(reported(".", &["check", "gen"]), ["gen/a.ts"]);

    let explicit = ["check", "--config", ".comment-lint.toml", ".."];
    assert_eq!(reported("app", &explicit), ["../a.ts", "a.ts", "gen/a.ts"]);
}

#[test]
fn list_follows_the_overrides() {
    let repo = Repo::new();
    repo.write("a.yml", "a: 1 # one\n")
        .write("gen/a.yml", "a: 1 # one\n")
        .write(
            "comment-lint.toml",
            "[[rules.trailing-note.allow]]\ncode = '^a: '\n[[overrides]]\nfiles = ['gen/**']\ndisable = ['trailing-note']\n",
        );
    assert_eq!(repo.run(&["list"]).stdout, "gen/a.yml:1: one\n");
}

#[test]
fn list_keeps_notes_when_the_allowed_form_does_not_match_or_the_rule_is_off() {
    let repo = Repo::new();
    repo.write("a.yml", "a: 1 # one\nb: 2 # two\n").write(
        "comment-lint.toml",
        "[[rules.trailing-note.allow]]\ncode = '^[ab]: '\ntext = '^one$'\n",
    );
    assert_eq!(repo.run(&["list"]).stdout, "a.yml:2: two\n");
    repo.write(
        "comment-lint.toml",
        "[rules.trailing-note]\nenabled = false\n[[rules.trailing-note.allow]]\ncode = '^[ab]: '\n",
    );
    assert_eq!(repo.run(&["list"]).stdout, "a.yml:1: one\na.yml:2: two\n");
}

#[test]
fn explain_lists_and_describes_rules() {
    let repo = Repo::new();
    let run = repo.run(&["explain"]);
    assert_eq!(run.code, 0);
    let ids: Vec<&str> = run
        .stdout
        .lines()
        .map(|line| line.split_whitespace().next().unwrap())
        .collect();
    assert_eq!(
        ids,
        [
            "block-comment",
            "docblock",
            "file-header",
            "max-lines",
            "required-pattern",
            "forbidden-pattern",
            "trailing-note"
        ]
    );
    assert!(
        run.stdout
            .contains("max-lines         Consecutive line comments"),
        "{}",
        run.stdout
    );

    let run = repo.run(&["explain", "max-lines"]);
    assert_eq!(run.code, 0);
    assert!(
        run.stdout
            .starts_with("max-lines\n\nConsecutive line comments"),
        "{}",
        run.stdout
    );
    assert!(run.stdout.contains("max (default 2)"), "{}", run.stdout);

    let run = repo.run(&["explain", "nope"]);
    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr.as_str()),
        (2, "", "comment-lint: unknown rule: nope\n")
    );
}

#[test]
fn unreadable_files_exit_with_two_after_reporting_the_rest() {
    let repo = Repo::new();
    repo.write("a.toml", "# header\n\nx = 1\n")
        .write("b.toml", [0xff, 0xfe, b'\n']);
    let run = repo.run(&["check"]);
    assert_eq!(run.code, 2);
    assert_eq!(run.stdout, format!("a.toml:1:1: {HEADER} [file-header]\n"));
    assert!(
        run.stderr.starts_with("comment-lint: b.toml: "),
        "{}",
        run.stderr
    );

    let run = repo.run(&["list"]);
    assert_eq!((run.code, run.stdout.as_str()), (2, "a.toml:1: header\n"));

    fs::remove_file(repo.dir().join("a.toml")).unwrap();
    assert_eq!(repo.run(&["check"]).code, 2);
}

#[test]
fn a_byte_order_mark_is_not_code() {
    let repo = Repo::new();
    repo.write("a.toml", "\u{feff}# header\n\nx = 1\n")
        .write("b.ts", "\u{feff}// header\n\na();\n")
        .write("c.php", "\u{feff}<?php\n// header\n\nf();\n")
        .write("d.yml", "\u{feff}# header\n\na: 1\n")
        .write("e.tf", "\u{feff}# header\n\nx = 1\n");
    let run = repo.run(&["check"]);
    assert_eq!(
        run.stdout,
        format!(
            "a.toml:1:1: {HEADER} [file-header]\nb.ts:1:1: {HEADER} [file-header]\nc.php:2:1: {HEADER} [file-header]\nd.yml:1:1: {HEADER} [file-header]\ne.tf:1:1: {HEADER} [file-header]\n"
        )
    );
    assert_eq!(run.stderr, "comment-lint: 5 violation(s)\n");
}

fn many_violations() -> String {
    (0..3000)
        .map(|number| format!("x{number} = [1] # note\n"))
        .collect()
}

#[test]
fn a_closed_stdout_keeps_the_exit_code() {
    let repo = Repo::new();
    repo.write("a.toml", many_violations());
    for args in [
        &["check"][..],
        &["check", "--format", "json"],
        &["list", "--all"],
    ] {
        let mut child = repo
            .command(env!("CARGO_BIN_EXE_comment-lint"))
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        drop(child.stdout.take());
        let output = child.wait_with_output().unwrap();
        let (code, summary) = match args[0] {
            "check" => (1, "comment-lint: 3000 violation(s)\n"),
            _ => (0, ""),
        };
        assert_eq!(
            (
                output.status.code(),
                String::from_utf8_lossy(&output.stderr)
            ),
            (Some(code), summary.into()),
            "{args:?}"
        );
    }
}

#[test]
fn closed_stdout_and_stderr_keep_the_exit_code() {
    let repo = Repo::new();
    repo.write("a.toml", many_violations());
    let mut child = repo
        .command(env!("CARGO_BIN_EXE_comment-lint"))
        .arg("check")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    drop(child.stderr.take());
    assert_eq!(child.wait().unwrap().code(), Some(1));
}

#[cfg(target_os = "linux")]
#[test]
fn a_failed_write_to_stdout_exits_with_two() {
    let repo = Repo::new();
    repo.write("a.toml", "x = [1] # note\n");
    for args in [
        &["check"][..],
        &["list"],
        &["explain"],
        &["explain", "docblock"],
    ] {
        let full = fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .unwrap();
        let output = repo
            .command(env!("CARGO_BIN_EXE_comment-lint"))
            .args(args)
            .stdout(full)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(
            stderr.starts_with("comment-lint: failed to write to stdout: "),
            "{args:?}: {stderr}"
        );
    }
}

#[test]
fn syntax_errors_are_warned_about() {
    let repo = Repo::new();
    repo.write("a.toml", "x = = 1 # note\n");
    let run = repo.run(&["check"]);
    assert_eq!(
        run.stderr.lines().next(),
        Some("comment-lint: a.toml: syntax error, comments may be incomplete")
    );
}

#[test]
fn github_annotations_hold_the_paths_that_were_not_read_in_full() {
    let repo = Repo::new();
    repo.write("a,b.toml", "x = = 1 # note\n");
    let run = repo.run(&["check", "--format", "github"]);
    assert_eq!(run.code, 0);
    assert_eq!(
        run.stdout,
        "::warning file=a%2Cb.toml,title=comment-lint::syntax error, comments may be incomplete\n"
    );

    repo.write("c.toml", "# header\n\nx = 1\n");
    let run = repo.run(&["check", "--format", "github", "c.toml", "missing.toml"]);
    assert_eq!(run.code, 2);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(lines.len(), 2, "{}", run.stdout);
    assert!(
        lines[0].starts_with("::error file=c.toml,line=1,col=1,title=comment-lint/file-header::"),
        "{}",
        run.stdout
    );
    assert!(
        lines[1].starts_with("::error file=missing.toml,title=comment-lint::"),
        "{}",
        run.stdout
    );
    assert!(lines[1].len() > "::error file=missing.toml,title=comment-lint::".len());
}

#[test]
fn json_holds_syntax_errors_without_changing_the_exit_code() {
    let repo = Repo::new();
    repo.write("a.php", "<?php\nfunction ( {\n");
    let errors = serde_json::json!([{
        "path": "a.php",
        "kind": "syntax",
        "message": "syntax error, comments may be incomplete"
    }]);
    for (command, key) in [("check", "violations"), ("list", "comments")] {
        let run = repo.run(&[command, "--format", "json"]);
        assert_eq!(run.code, 0);
        assert_eq!(
            run.stderr,
            "comment-lint: a.php: syntax error, comments may be incomplete\n"
        );
        let report: Value = serde_json::from_str(&run.stdout).unwrap();
        assert_eq!(report, serde_json::json!({key: [], "errors": errors}));
    }
}

#[test]
fn running_outside_a_repository_fails() {
    let root = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_comment-lint"))
        .arg("check")
        .current_dir(root.path())
        .env("GIT_CEILING_DIRECTORIES", root.path().parent().unwrap())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("comment-lint: git failed: "));
}

#[test]
fn running_without_git_fails() {
    let repo = Repo::new();
    let output = repo
        .command(env!("CARGO_BIN_EXE_comment-lint"))
        .arg("check")
        .env("PATH", repo.dir())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&output.stderr).starts_with("comment-lint: failed to run git: ")
    );
}

#[test]
fn usage_errors_exit_with_two() {
    let repo = Repo::new();
    assert_eq!(repo.run(&[]).code, 2);
    assert_eq!(repo.run(&["check", "--format", "xml"]).code, 2);
    assert_eq!(
        repo.run(&["--version"]).stdout,
        format!("comment-lint {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[cfg(target_os = "linux")]
#[test]
fn a_missing_path_exits_with_two_when_stderr_cannot_be_written() {
    let repo = Repo::new();
    let full = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .unwrap();
    let status = repo
        .command(env!("CARGO_BIN_EXE_comment-lint"))
        .args(["check", "missing.toml"])
        .stderr(full)
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(2));
}

fn number(item: &Value, key: &str) -> u64 {
    item[key].as_u64().unwrap()
}

fn position(item: &Value) -> String {
    let (line, end_line) = (number(item, "line"), number(item, "end_line"));
    format!("{line}-{end_line}:{}", number(item, "column"))
}

#[test]
fn corpus_output_matches_the_snapshots() {
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus");
    let repo = Repo::new();
    let mut names: Vec<String> = Vec::new();
    for entry in fs::read_dir(corpus).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        repo.write(&name, fs::read(entry.path()).unwrap());
        names.push(name);
    }
    names.sort();
    let report = |args: &[&str]| -> Value {
        let run = repo.run(args);
        let report: Value = serde_json::from_str(&run.stdout).unwrap();
        assert_eq!(report["errors"], serde_json::json!([]), "{args:?}");
        report
    };
    for name in names.iter().filter(|name| *name != "comment-lint.toml") {
        let check = report(&["check", "--format", "json", name]);
        let all = report(&["list", "--all", "--format", "json", name]);
        let judged = report(&["list", "--format", "json", name]);
        let judged: Vec<String> = judged["comments"]
            .as_array()
            .unwrap()
            .iter()
            .map(position)
            .collect();

        let mut lines = vec!["check".to_string()];
        for violation in check["violations"].as_array().unwrap() {
            lines.push(format!(
                "  {} {}: {}",
                position(violation),
                violation["rule"].as_str().unwrap(),
                violation["message"].as_str().unwrap()
            ));
        }
        lines.push("list --all (* is left out without --all)".to_string());
        for comment in all["comments"].as_array().unwrap() {
            let mark = match judged.contains(&position(comment)) {
                true => ' ',
                false => '*',
            };
            let place = match comment["trailing"].as_bool().unwrap() {
                true => format!(" after {}", comment["code"]),
                false => String::new(),
            };
            lines.push(format!(
                "{mark} {} {}{place}: {}",
                position(comment),
                comment["kind"].as_str().unwrap(),
                comment["text"]
            ));
        }
        insta::assert_snapshot!(name.replace('.', "_"), lines.join("\n"));
    }
}
