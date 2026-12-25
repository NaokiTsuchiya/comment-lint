use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

use serde_json::Value;
use tempfile::TempDir;

use crate::schema;

pub struct Repo {
    pub root: TempDir,
}

pub struct Run {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Repo {
    pub fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("repo")).unwrap();
        fs::write(root.path().join("gitconfig"), "").unwrap();
        let repo = Self { root };
        repo.git(&["init", "-q", "-b", "main"]);
        repo
    }

    pub fn dir(&self) -> PathBuf {
        self.root.path().join("repo")
    }

    pub fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command
            .current_dir(self.dir())
            .env("GIT_CONFIG_GLOBAL", self.root.path().join("gitconfig"))
            .env("GIT_CONFIG_NOSYSTEM", "1");
        command
    }

    pub fn git(&self, args: &[&str]) {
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

    pub fn write(&self, name: &str, content: impl AsRef<[u8]>) -> &Self {
        let path = self.dir().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
        self
    }

    pub fn configure_git(&self, config: &str) -> &Self {
        fs::write(self.root.path().join("gitconfig"), config).unwrap();
        self
    }

    pub fn commit(&self) -> &Self {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", "commit"]);
        self
    }

    pub fn run(&self, args: &[&str]) -> Run {
        self.run_in(".", args)
    }

    pub fn run_in(&self, directory: &str, args: &[&str]) -> Run {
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

    pub fn copy(&self, from: &Path, to: &str) {
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let name = format!("{to}{}", entry.file_name().to_str().unwrap());
            if entry.path().is_dir() {
                self.copy(&entry.path(), &format!("{name}/"));
            } else {
                self.write(&name, fs::read(entry.path()).unwrap());
            }
        }
    }

    pub fn report(&self, directory: &str, args: &[&str]) -> Value {
        let run = self.run_in(directory, &[args, &["--format", "json"]].concat());
        let report: Value = serde_json::from_str(&run.stdout).expect(&run.stderr);
        schema::assert_valid(args[0], &report);
        report
    }
}

pub fn fixtures(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(name)
}

pub fn assert_generated(path: &Path, generated: &str) {
    if env::var("INSTA_UPDATE").is_ok_and(|value| value == "always") {
        fs::write(path, generated).unwrap();
        return;
    }
    let written = fs::read_to_string(path).unwrap();
    let hint = format!(
        "run `INSTA_UPDATE=always cargo test --test cli` and read the diff of {}",
        path.display()
    );
    for (written, generated) in written.lines().zip(generated.lines()) {
        assert_eq!(written, generated, "{hint}");
    }
    assert_eq!(written, generated, "{hint}");
}
