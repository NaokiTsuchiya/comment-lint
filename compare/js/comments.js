const fs = require("node:fs");
const path = require("node:path");
const ts = require("typescript");
const yaml = require("yaml");

const { TSX, TS, JSX } = ts.ScriptKind;
const SCRIPTS = { ".tsx": TSX, ".ts": TS, ".mts": TS, ".cts": TS, ".js": JSX, ".mjs": JSX, ".cjs": JSX, ".jsx": JSX };

function script(source, kind) {
  const file = ts.createSourceFile("a", source, ts.ScriptTarget.Latest, true, kind);
  const lines = new Set();
  const lineOf = (position) => source.slice(0, position).split("\n").length;
  const add = (range) => {
    const first = lineOf(range.pos);
    const last = lineOf(range.end - 1);
    for (let line = first; line <= last; line += 1) lines.add(line);
  };
  const seen = new Set();
  const pending = [file];
  while (pending.length > 0) {
    const node = pending.pop();
    if (!ts.isToken(node)) {
      pending.push(...node.getChildren(file).filter((child) => !ts.isJSDoc(child)));
      continue;
    }
    if (node.kind === ts.SyntaxKind.JsxText) continue;
    const ranges = [
      ...(ts.getLeadingCommentRanges(source, node.pos) ?? []),
      ...(ts.getTrailingCommentRanges(source, node.pos) ?? []),
    ];
    for (const range of ranges) {
      if (range.end > node.getStart(file) || seen.has(range.pos)) continue;
      seen.add(range.pos);
      add(range);
    }
  }
  return { ok: file.parseDiagnostics.length === 0, lines: [...lines] };
}

function config(source) {
  const lines = [];
  let line = 1;
  for (const token of new yaml.Lexer().lex(source)) {
    if (token.startsWith("#")) lines.push(line);
    line += token.split("\n").length - 1;
  }
  const documents = yaml.parseAllDocuments(source, { logLevel: "silent", uniqueKeys: false });
  return { ok: documents.every((document) => document.errors.length === 0), lines };
}

const root = process.argv[2];
const found = {};
for (const name of fs.readdirSync(root, { recursive: true })) {
  const extension = path.extname(name);
  const isYaml = extension === ".yaml" || extension === ".yml";
  const file = path.join(root, name);
  if ((!isYaml && !(extension in SCRIPTS)) || !fs.statSync(file).isFile()) continue;
  const source = fs.readFileSync(file, "utf8").replace(/^\uFEFF/, "");
  found[name] = isYaml ? config(source) : script(source, SCRIPTS[extension]);
}
fs.writeSync(1, JSON.stringify(found));
