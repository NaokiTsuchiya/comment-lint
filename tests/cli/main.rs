mod cases;
mod corpus;
mod examples;
mod repo;
mod schema;

use std::fs;
use std::process::{Command, Stdio};

use serde_json::Value;

use crate::repo::Repo;

const HEADER: &str = "a comment at the top of a file, detached from code, is not allowed";
const TRAILING: &str =
    "a trailing comment is allowed only right after a string, number or date literal";

#[test]
fn a_config_outside_the_repository_is_not_read() {
    let repo = Repo::new();
    fs::write(
        repo.root.path().join("comment-lint.toml"),
        "[rules.block-comment]\nenabled = false\n",
    )
    .unwrap();
    repo.write("app/a.ts", "a(); /* b */\n");
    assert_eq!(repo.run_in("app", &["check"]).code, 1);
}

#[test]
fn changed_since_reports_a_run_when_one_of_its_lines_changed() {
    let repo = Repo::new();
    repo.write("a.ts", "a();\n// one,\n// two.\nb(); // note\n")
        .commit();
    repo.write("a.ts", "a();\n// one,\n// two!\nb(); // note\n");
    assert_eq!(
        repo.run(&["list", "--changed-since", "HEAD"]).stdout,
        "a.ts:2: one, two!\n"
    );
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
fn a_file_git_ignores_is_named_when_nothing_was_read() {
    let repo = Repo::new();
    repo.write(".gitignore", "a.ts\n")
        .write("a.ts", "/* a */\n");
    let run = repo.run(&["check", "a.ts"]);
    assert_eq!(
        (run.code, run.stderr.as_str()),
        (0, "comment-lint: a.ts: not read: git ignores it\n")
    );
    let run = repo.run(&["check", "missing.ts"]);
    assert_eq!((run.code, run.stderr.lines().count()), (2, 1));
}

#[test]
fn changed_since_without_a_change_is_silent_unless_nothing_can_be_read() {
    let repo = Repo::new();
    repo.write("a.toml", "x = 1\n")
        .write("b.md", "b\n")
        .commit();
    let run = repo.run(&["check", "--changed-since", "HEAD", "a.toml", "b.md"]);
    assert_eq!((run.code, run.stderr.as_str()), (0, ""));
    let run = repo.run(&["check", "--changed-since", "HEAD", "b.md"]);
    assert_eq!(
        (run.code, run.stderr.as_str()),
        (
            0,
            "comment-lint: b.md: not read: its name is not one of a supported language\n"
        )
    );
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_is_named_when_nothing_was_read() {
    use std::os::unix::fs::symlink;

    let repo = Repo::new();
    repo.write("real/a.md", "a\n");
    symlink("real", repo.dir().join("link")).unwrap();
    fs::create_dir(repo.dir().join("sub")).unwrap();
    symlink("../real/a.md", repo.dir().join("sub/a.toml")).unwrap();
    assert_eq!(
        repo.run(&["check", "link", "sub"]).stderr,
        "comment-lint: link: not read: it is a symbolic link to a directory\n\
         comment-lint: sub: not read: no file to read in this directory\n"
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
    repo.write("app/i/a.toml", "# b\n\nx = 1\n");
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
                item["line"],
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
fn changed_since_reads_files_that_git_shows_as_binary() {
    let repo = Repo::new();
    repo.write(".gitattributes", "marked.toml -diff\n")
        .write("marked.toml", "x = 1\n")
        .write("zero.toml", "x = 1\n")
        .commit();
    repo.write("marked.toml", "x = 1\ny = [2] # added\n")
        .write("zero.toml", "x = 1\ny = [2] # added\nz = \"\0\"\n");
    let run = repo.run(&["list", "--changed-since", "main"]);
    assert_eq!(run.code, 0);
    assert_eq!(run.stdout, "marked.toml:2: added\nzero.toml:2: added\n");
}

#[cfg(target_os = "linux")]
#[test]
fn a_file_name_that_is_not_utf8_is_read() {
    use std::os::unix::ffi::OsStrExt;

    let repo = Repo::new();
    let name = std::ffi::OsStr::from_bytes(b"caf\xe9.toml");
    let found = "caf\u{fffd}.toml:1: note\n";
    fs::write(repo.dir().join(name), "x = [1] # note\n").unwrap();
    repo.commit();
    assert_eq!(repo.run(&["list"]).stdout, found);
    assert_eq!(repo.run(&["list", "--changed-since", "main"]).stdout, "");

    fs::write(repo.dir().join(name), "y = [1] # note\n").unwrap();
    assert_eq!(repo.run(&["list", "--changed-since", "main"]).stdout, found);

    repo.git(&["rm", "-q", "--cached", "-r", "."]);
    repo.git(&["commit", "-q", "-m", "commit"]);
    assert_eq!(repo.run(&["list", "--changed-since", "main"]).stdout, found);
}

#[test]
fn yaml_nested_too_deeply_does_not_stop_the_other_files() {
    let repo = Repo::new();
    repo.write("a.yml", "- ".repeat(400) + "a\n")
        .write("b.yml", "x: [1] # note\n");
    let run = repo.run(&["list"]);
    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr.as_str()),
        (
            2,
            "b.yml:1: note\n",
            "comment-lint: a.yml: nested too deeply to read\n"
        )
    );
}

#[test]
fn a_deeply_nested_script_does_not_stop_the_process() {
    let repo = Repo::new();
    let (open, close) = ("{".repeat(10_000), "}".repeat(10_000));
    repo.write("a.js", format!("// before\n{open}{close}\n// after\n"));
    let run = repo.run(&["list"]);
    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr.as_str()),
        (0, "a.js:1: before\na.js:3: after\n", "")
    );
}

#[test]
fn changed_since_fails_only_for_unread_comments_on_added_lines() {
    let repo = Repo::new();
    repo.write("a.sh", "x=1\necho \"never closed\n# old\n")
        .commit();
    repo.write("a.sh", "x=2\necho \"never closed\n# old\n");
    let run = repo.run(&["check", "--changed-since", "main"]);
    assert_eq!(
        (run.code, run.stderr.as_str()),
        (
            0,
            "comment-lint: a.sh: syntax error, comments may be incomplete\n"
        )
    );

    repo.write("a.sh", "x=1\necho \"never closed\n# old\n# new\n");
    let run = repo.run(&["check", "--changed-since", "main"]);
    assert_eq!(
        (run.code, run.stderr.as_str()),
        (
            2,
            "comment-lint: a.sh: syntax error, lines that look like comments were not read: 4\n"
        )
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
fn github_annotations_hold_the_paths_that_were_not_read() {
    let repo = Repo::new();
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
