import ast
import hashlib
import io
import json
import shutil
import subprocess
import sys
import tarfile
import tokenize
import urllib.request
import warnings
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
WORK = HERE.parent / "target" / "compare"
FILES = WORK / "files"
LANGUAGES = {
    "PHP": [".php"],
    "TypeScript": [".ts", ".mts", ".cts", ".tsx"],
    "JavaScript": [".js", ".mjs", ".cjs", ".jsx"],
    "Python": [".py", ".pyi"],
    "Rust": [".rs"],
    "YAML": [".yml", ".yaml"],
    "HCL": [".tf", ".hcl", ".tfvars"],
    "TOML": [".toml"],
    "Shell": [".sh", ".bash"],
}
EXTENSIONS = {extension: name for name, all_of in LANGUAGES.items() for extension in all_of}
READERS = [
    (HERE / "js", ["node", "comments.js"]),
    (HERE / "php", ["php", "comments.php"]),
    (HERE / "rust", ["cargo", "run", "--quiet", "--release", "--locked", "--"]),
    (HERE / "go", ["go", "run", "."]),
]
# Valid files with a syntax error, and comment lines not read there.
UNREAD_AT_MOST = {
    "TypeScript": (531, 0),
    "JavaScript": (4, 0),
    "Python": (24, 6),
    "Rust": (3, 0),
    "Shell": (21, 330),
}
SHOWN = 5


def download(digest, url):
    archive = WORK / digest
    if not archive.exists():
        with urllib.request.urlopen(url, timeout=120) as response:
            content = response.read()
        if hashlib.sha256(content).hexdigest() != digest:
            sys.exit(f"{url}: the SHA-256 is not {digest}")
        archive.write_bytes(content)
    return archive


def unpack(archive, directory):
    wanted = lambda name: Path(name).suffix in EXTENSIONS
    if zipfile.is_zipfile(archive):
        with zipfile.ZipFile(archive) as files:
            files.extractall(directory, [name for name in files.namelist() if wanted(name)])
        return
    with tarfile.open(archive) as files:
        members = [member for member in files if member.isfile() and wanted(member.name)]
        files.extractall(directory, members, filter="data")


def collect():
    shutil.rmtree(FILES, ignore_errors=True)
    FILES.mkdir(parents=True)
    for line in (HERE / "corpus.txt").read_text().splitlines():
        digest, url = line.split()
        unpack(download(digest, url), FILES / digest[:8])
    for path in FILES.rglob("*"):
        if path.is_file() and not is_utf8(path):
            path.unlink()
    subprocess.run(["git", "init", "--quiet", FILES], check=True)


def is_utf8(path):
    try:
        path.read_bytes().decode()
    except UnicodeDecodeError:
        return False
    return True


def read_python(path):
    source = path.read_bytes()
    try:
        ast.parse(source)
        tokens = list(tokenize.tokenize(io.BytesIO(source).readline))
    except MemoryError:
        print(f"{path.relative_to(FILES)}: Python gave up with a MemoryError", file=sys.stderr)
        return {"ok": False, "lines": []}
    except (SyntaxError, ValueError, tokenize.TokenError):
        return {"ok": False, "lines": []}
    comments = [token for token in tokens if token.type == tokenize.COMMENT]
    shebang = lambda token: token.start == (1, 0) and token.string.startswith("#!")
    return {"ok": True, "lines": [token.start[0] for token in comments if not shebang(token)]}


def read_with_parsers():
    warnings.simplefilter("ignore")
    found = {
        path.relative_to(FILES).as_posix(): read_python(path)
        for path in FILES.rglob("*")
        if EXTENSIONS.get(path.suffix) == "Python"
    }
    for directory, command in READERS:
        output = subprocess.run([*command, FILES], cwd=directory, check=True, stdout=subprocess.PIPE)
        found |= json.loads(output.stdout)
    return found


def read_with_comment_lint(binary):
    command = [binary, "list", "--all", "--format", "json"]
    output = subprocess.run(command, cwd=FILES, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    report = json.loads(output.stdout)
    lines = {}
    for comment in report["comments"]:
        covered = range(comment["line"], comment["end_line"] + 1)
        lines.setdefault(comment["path"], set()).update(covered)
    return lines, {error["path"]: error["kind"] for error in report["errors"]}


def main():
    collect()
    expected = read_with_parsers()
    actual, errors = read_with_comment_lint(Path(sys.argv[1]).resolve())
    files = [path for path in FILES.rglob("*") if path.is_file() and ".git" not in path.parts]
    missing = {path.relative_to(FILES).as_posix() for path in files} - expected.keys()
    if missing:
        sys.exit(f"no parser read {sorted(missing)[:SHOWN]}")

    differences = []
    worse = []
    print("| Language | Files compared | Comment lines | Files that differ | Valid files with a syntax error | Comment lines not read there |")
    print("| --- | --- | --- | --- | --- | --- |")
    for language in LANGUAGES:
        valid = {
            path: set(result["lines"])
            for path, result in expected.items()
            if result["ok"] and EXTENSIONS[Path(path).suffix] == language
        }
        compared = {path: lines for path, lines in valid.items() if path not in errors}
        if not compared:
            sys.exit(f"no {language} file was compared")
        different = [path for path in sorted(compared) if compared[path] != actual.get(path, set())]
        for path in different[:SHOWN]:
            lines = sorted(compared[path] ^ actual.get(path, set()))
            differences.append(f"{path}: lines {lines[:SHOWN]}")
        unread = [path for path in valid if path in errors]
        lost = sum(len(valid[path] - actual.get(path, set())) for path in unread)
        total = sum(map(len, compared.values()))
        print(f"| {language} | {len(compared)} | {total} | {len(different)} | {len(unread)} | {lost} |")
        files_at_most, lines_at_most = UNREAD_AT_MOST.get(language, (0, 0))
        if len(unread) > files_at_most or lost > lines_at_most:
            worse.append(f"- {language}: {len(unread)} files and {lost} lines, at most {files_at_most} and {lines_at_most}")
    if differences:
        print(f"\nOnly one of comment-lint and the parser sees a comment on these lines, at most {SHOWN} files per language:\n")
        print("\n".join(f"- `{difference}`" for difference in differences))
    if worse:
        print("\nMore valid files have a syntax error, or more comment lines are not read there, than `UNREAD_AT_MOST` allows:\n")
        print("\n".join(worse))
    if differences or worse:
        sys.exit(1)


main()
