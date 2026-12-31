// Copyright (c) 2026 Kevin J. Rice
// Given the assistant catalog, its examples, questions and installed resource agree.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import test from "node:test";

const root = fileURLToPath(new URL("../", import.meta.url));
const python = process.env.ASSISTANT_PYTHON || "python3";

function run(args) {
  const result = spawnSync(python, args, { cwd: root, encoding: "utf8", timeout: 10000 });
  assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
}

test("missing entries and wrong examples are detected", () => {
  run(["tools/check_assistant.py", "pyrmathfluidfriction", "--self-test"]);
});

test("every example and question passes the assistant check", () => {
  run(["tools/check_assistant.py", "pyrmathfluidfriction"]);
});

test("package resource equals the documented catalog", () => {
  run(["-c", [
    "from importlib.resources import files",
    "from pathlib import Path",
    "import sys",
    "resource = files('pyrmathfluidfriction').joinpath('assistant.json')",
    "assert resource.read_bytes() == Path('docs/assistant/functions.json').read_bytes()",
    "if sys.prefix != sys.base_prefix:",
    "    assert Path(str(resource)).is_relative_to(Path(sys.prefix))",
  ].join("\n")]);
});

test("metadata identifies real forms, sources and structured output fields", () => {
  run(["-c", [
    "import json, tomllib",
    "from pathlib import Path",
    "import pyrmathfluidfriction as package",
    "data = json.loads(Path('docs/assistant/functions.json').read_text())",
    "works = tomllib.loads(Path('docs/bibliography/works.toml').read_text())",
    "entries = data['functions']",
    "assert data['library'] == 'pyrmathfluidfriction'",
    "assert {e['group'] for e in entries} == {g['id'] for g in data['groups']}",
    "for entry in entries:",
    "    assert all(hasattr(package, name) for name in entry['forms'])",
    "    assert entry['source'] in works or entry['source'] in {'definition', 'derivation'}",
    "    assert all(isinstance(p[k], str) and p[k] for p in entry['inputs'] + entry['outputs'] for k in ('name', 'unit', 'meaning'))",
    "record = next(e for e in entries if e['function'] == 'pipe_pressure_drop')",
    "assert isinstance(record['example']['result'], dict)",
    "assert set(record['example']['result']) == {p['name'] for p in record['outputs']}",
    "assert record['whole_task']",
  ].join("\n")]);
});
