use std::fs;

use crate::repo::{Repo, Run, assert_generated, fixtures};

const PAGE: &str = "README.md";
const PROMPT: &str = "$ comment-lint ";

fn output(run: &Run) -> String {
    let mut output = run.stdout.clone();
    for line in run.stderr.lines() {
        output.push_str(&format!("[stderr] {line}\n"));
    }
    if run.code != 0 {
        output.push_str(&format!("[exit {}]\n", run.code));
    }
    output
}

fn generated(page: &str, repo: &Repo) -> String {
    let mut generated = String::new();
    let mut in_console = false;
    let mut commands = 0;
    for line in page.lines() {
        if line.starts_with("```") {
            in_console = line == "```console";
        }
        let command = line.split_once(PROMPT).filter(|_| in_console);
        if !in_console || line == "```console" || command.is_some() {
            generated.push_str(&format!("{line}\n"));
        }
        if let Some((directory, args)) = command {
            let args: Vec<&str> = args.split(' ').collect();
            generated.push_str(&output(&repo.run_in(directory, &args)));
            commands += 1;
        }
    }
    assert!(commands > 0, "no line starts with `{PROMPT}`:\n{page}");
    generated
}

#[test]
fn pages_show_what_the_commands_print() {
    for entry in fs::read_dir(fixtures("cases")).unwrap() {
        let directory = entry.unwrap().path();
        let path = directory.join(PAGE);
        let page =
            fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let repo = Repo::new();
        repo.copy(&directory, "");
        fs::remove_file(repo.dir().join(PAGE)).unwrap();
        assert_generated(&path, &generated(&page, &repo));
    }
}
