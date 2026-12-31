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
    "resource = files('pyrmathfluidfriction').joinpath('assistant.json')",
    "assert resource.read_bytes() == Path('docs/assistant/functions.json').read_bytes()",
  ].join("\n")]);
});
