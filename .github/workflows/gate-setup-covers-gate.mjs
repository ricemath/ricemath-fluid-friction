// Proves that gate-setup.sh installs every tool that tools/gate.sh requires.
// A tool removed from the setup makes this test fail and name the tool.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';
const repo = join(fileURLToPath(import.meta.url), '..', '..', '..');
const MARKERS = {
  'aarch64-linux-gnu-gcc': 'gcc-aarch64-linux-gnu', 'clang-tidy': 'clang-tidy', cppcheck: 'cppcheck',
  'c++': 'build-essential', cc: 'build-essential', 'g++': 'build-essential', gcc: 'build-essential',
  gofumpt: 'mvdan.cc/gofumpt@', goimports: 'x/tools/cmd/goimports@',
  'golangci-lint': 'golangci-lint/v2/cmd/golangci-lint@', staticcheck: 'cmd/staticcheck@',
  maturin: 'maturin==', ruff: 'ruff==', pytest: 'pytest==',
  mh_style: 'miss_hit==', mh_lint: 'miss_hit==', mh_metric: 'miss_hit==',
  mkoctfile: 'liboctave-dev', octave: ' octave ', perlcritic: 'libperl-critic-perl', perltidy: 'perltidy',
  prove: 'libtest2-suite-perl', 'qemu-aarch64': 'qemu-user', tsc: 'typescript@', eslint: 'eslint@',
  prettier: 'prettier@', wine: ' wine ', 'x86_64-w64-mingw32-gcc': 'gcc-mingw-w64-x86-64',
};
// These come with the runner image ubuntu-24.04 or with the pinned actions of ci.yml.
const RUNNER_IMAGE = new Set(['cargo', 'go', 'node', 'perl', 'python3', 'rustup']);

function gateTools() {
  const gate = readFileSync(join(repo, 'tools/gate.sh'), 'utf8');
  const tools = new Set();
  for (const m of gate.matchAll(/^for tool in ([^;]+);/gm)) m[1].trim().split(/\s+/).forEach((t) => tools.add(t));
  return [...tools].sort();
}
function missing(setup) {
  return gateTools().filter((t) => !RUNNER_IMAGE.has(t) && !(MARKERS[t] && setup.includes(MARKERS[t])));
}

const setupText = readFileSync(join(repo, '.github/workflows/gate-setup.sh'), 'utf8');

test('the setup installs every tool that tools/gate.sh requires', () => {
  assert.ok(gateTools().length > 20);
  assert.deepEqual(missing(setupText), []);
});
test('the setup refreshes the package index before it installs', () => {
  assert.match(setupText, /apt-get update[\s\S]*apt-get install/);
});
test('a tool removed from the setup is found and named', () => {
  const broken = setupText.replaceAll('liboctave-dev', '');
  assert.deepEqual(missing(broken), ['mkoctfile']);
});
