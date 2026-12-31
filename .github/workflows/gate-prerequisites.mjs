// Proves tools/gate.sh fails closed when a required tool or Rust target is missing,
// and that workflow actions are pinned to a full commit hash.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';
const file = fileURLToPath(import.meta.url);
const repo = join(file, '..', '..', '..');
const TOOLS = [
  'aarch64-linux-gnu-gcc', 'ar', 'as', 'awk', 'bash', 'c++', 'cargo', 'cc', 'clang-tidy', 'cat', 'cobc', 'cmp',
  'cp', 'cppcheck', 'cut', 'diff', 'dirname', 'dotnet', 'env', 'eslint', 'find', 'fpm', 'g++', 'gcc',
  'gfortran', 'git', 'gnatcheck', 'go', 'gofmt', 'gofumpt', 'goimports', 'golangci-lint', 'grep', 'head',
  'jar', 'java', 'javac', 'javadoc', 'kotlinc', 'ld', 'make', 'maturin', 'mh_lint', 'mh_metric', 'mh_style',
  'mkdir', 'mkoctfile', 'mktemp', 'nm', 'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'php',
  'pkg-config', 'podchecker', 'prettier', 'prove', 'pyright', 'python3', 'qemu-aarch64', 'qemu-x86_64', 'R', 'Rscript', 'readelf',
  'readlink', 'rm', 'ruff', 'rustc', 'rustup', 'sed', 'sh', 'sort', 'staticcheck', 'swift', 'tail', 'tar', 'tee', 'touch', 'tsc',
  'wine', 'x86_64-w64-mingw32-gcc',
];
const TARGETS = ['aarch64-unknown-linux-gnu', 'thumbv7em-none-eabihf',
  'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];
const PINNED_USES =
  /^\s*-?\s*uses:\s+[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)*@[0-9a-f]{40} #\s+\S.*$/;
export function checkWorkflowPins(dir) {
  let names;
  try {
    names = readdirSync(dir).filter((name) => name.endsWith('.yml'));
  } catch (error) {
    if (error && error.code === 'ENOENT') return [];
    throw error;
  }
  const errors = [];
  for (const name of names.sort()) {
    const lines = readFileSync(join(dir, name), 'utf8').split(/\r?\n/);
    for (let index = 0; index < lines.length; index += 1) {
      const line = lines[index];
      // Retired GitHub runners: a job on macos-13 never starts and one on macos-14 is refused.
      if (/\bmacos-1[34]\b/.test(line)) errors.push(`${name}:${index + 1}: retired runner: ${line.trim()}`);
      if (!/^\s*-?\s*uses:/.test(line)) continue;
      if (!PINNED_USES.test(line)) errors.push(`${name}:${index + 1}: unpinned uses: ${line.trim()}`);
    }
  }
  return errors;
}
const checkArg = process.argv.indexOf('--check-workflows');
if (checkArg !== -1) {
  const dir = process.argv[checkArg + 1];
  if (!dir) throw new Error('--check-workflows needs a directory');
  const errors = checkWorkflowPins(dir);
  for (const error of errors) process.stderr.write(`gate: ERROR: ${error}\n`);
  process.exit(errors.length ? 1 : 0);
}
function escapeRegExp(value) {
  return value.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}
function writeExecutable(dir, name, body) { writeFileSync(join(dir, name), body, { mode: 0o755 }); }
function runGate(options) {
  const home = mkdtempSync(join(tmpdir(), 'gate-prereq-'));
  const bin = join(home, 'bin');
  mkdirSync(bin);
  const include = join(home, 'include');
  mkdirSync(include);
  if (options.missingRuntime !== 'Python header Python.h') writeFileSync(join(include, 'Python.h'), '');
  const sysroot = join(home, 'sysroot');
  if (options.missingRuntime !== 'aarch64 sysroot') mkdirSync(sysroot);
  for (const name of ['@types/node', 'typescript-eslint']) {
    if (options.missingRuntime !== `JavaScript package ${name}`) {
      mkdirSync(join(home, 'js-tools/node_modules', name), { recursive: true });
    }
  }
  try {
    for (const tool of TOOLS) {
      if (tool === options.missingTool || options.missingTools?.includes(tool)) continue;
      if (tool === 'cargo') {
        writeExecutable(bin, tool, `#!/bin/sh
case "$1" in
  fmt) [ "$MISSING_RUNTIME" != "Rust component rustfmt" ]; exit $? ;;
  clippy) [ "$MISSING_RUNTIME" != "Rust component clippy" ]; exit $? ;;
esac
echo unexpected cargo invocation >&2
exit 73
`);
      } else if (tool === 'rustup') {
        if (options.rustupStatus) {
          writeExecutable(bin, tool, `#!/bin/sh\nexit ${options.rustupStatus}\n`);
        } else {
          const installed = TARGETS.filter((target) => target !== options.missingTarget);
          const args = installed.map((target) => `'${target}'`).join(' ');
          const pinnedArgs = TARGETS.map((target) => `'${target}'`).join(' ');
          writeExecutable(bin, tool, `#!/bin/sh\nif [ "$1" = +1.100.1 ] || [ "$RUSTUP_TOOLCHAIN" = 1.100.1 ]; then\n  printf '%s\\n' ${pinnedArgs}\nelse\n  printf '%s\\n' ${args}\nfi\n`);
        }
      } else if (tool === 'python3') {
        writeExecutable(bin, tool, `#!/bin/sh
case "$2" in
  *sysconfig*) printf '%s\\n' '${include}'; exit 0 ;;
  "import maturin"|"import build") echo unexpected optional Python module >&2; exit 77 ;;
esac
[ "$MISSING_RUNTIME" != "Python module \${2#import }" ]
`);
      } else if (tool === 'perl') {
        writeExecutable(bin, tool, '#!/bin/sh\n[ "$MISSING_RUNTIME" != "Perl module ${1#-M}" ]\n');
      } else if (tool === 'Rscript') {
        writeExecutable(bin, tool, `#!/bin/sh
[ "$2" != "library(\${MISSING_RUNTIME#R package })" ]
`);
      } else {
        writeExecutable(bin, tool, '#!/bin/sh\nexit 0\n');
      }
    }
    const gate = readFileSync(join(repo, 'tools/gate.sh'), 'utf8');
    const invocation = options.preflightOnly
      ? ['-c', gate.slice(0, gate.indexOf('\ncd ')).replaceAll('/usr/aarch64-linux-gnu', sysroot)
        + '\nprintf "prerequisites passed\\n"']
      : [join(repo, 'tools/gate.sh')];
    return spawnSync('/bin/bash', invocation, {
      env: { HOME: home, PATH: bin, RICEMATH_JS_TOOLS: join(home, 'js-tools'),
        MISSING_RUNTIME: options.missingRuntime ?? '' },
      encoding: 'utf8', timeout: 1000,
    });
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
}
function assertGateFailure(result, message) {
  const text = `${result.stdout ?? ''}${result.stderr ?? ''}`;
  assert.equal(result.status, 1, text);
  assert.match(text, /MISSING TOOL:/);
  assert.match(text, new RegExp(escapeRegExp(message)));
  assert.equal(text.includes('SKIPPED'), false, text);
  assert.equal(text.includes('GATE GREEN'), false, text);
  assert.equal(text.includes('unexpected cargo invocation'), false, text);
}
for (const tool of TOOLS) {
  test(`missing tool ${tool} fails before any cargo command`, () => {
    assertGateFailure(runGate({ missingTool: tool }), `MISSING TOOL: ${tool}`);
  });
}
for (const target of TARGETS) {
  test(`missing Rust target ${target} fails before any cargo command`, () => {
    assertGateFailure(runGate({ missingTarget: target }), `MISSING TOOL: Rust target ${target}`);
  });
}
test('a failing rustup reports that installed targets cannot be listed', () => {
  assertGateFailure(runGate({ rustupStatus: 9 }), 'cannot list installed Rust targets');
});
test('gate scripts never print SKIPPED', () => {
  for (const name of ['tools/gate.sh', 'kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh',
    ...readdirSync(join(repo, 'tools/gate.d')).map((part) => `tools/gate.d/${part}`)]) {
    assert.doesNotMatch(readFileSync(join(repo, name), 'utf8'), /SKIPPED/, name);
  }
  const text = readFileSync(join(repo, 'tools/gate.sh'), 'utf8');
  assert.doesNotMatch(text, /\bhave_go\b/);
  assert.doesNotMatch(text, /\bxll_ready\b/);
  assert.doesNotMatch(text, /^have\(\)/m);
});
test('all missing programs are named together before any check starts', () => {
  const result = runGate({ missingTools: ['cargo', 'node', 'perl'] });
  for (const tool of ['cargo', 'node', 'perl']) assertGateFailure(result, `MISSING TOOL: ${tool}`);
});
// Given missing runtime prerequisites, when startup runs, then it names them and exits 1.
for (const missingRuntime of ['Perl module FFI::Platypus', 'Perl module Test2::V0',
  'Python module pytest', 'Python module pip', 'Python module venv', 'Python header Python.h',
  'R package testthat', 'R package codetools', 'JavaScript package @types/node',
  'JavaScript package typescript-eslint', 'Rust component rustfmt', 'Rust component clippy',
  'aarch64 sysroot']) {
  test(`missing ${missingRuntime} fails during startup`, () => {
    assertGateFailure(runGate({ preflightOnly: true, missingRuntime }), `MISSING TOOL: ${missingRuntime}`);
  });
}
// Given a program-only maturin installation, when prerequisites pass, then no optional module is required.
test('startup accepts all prerequisites without Python maturin or build modules', () => {
  const result = runGate({ preflightOnly: true });
  assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
  assert.equal(result.stdout.trim(), 'prerequisites passed');
  assert.equal(result.stderr, '');
});
test('startup list matches the tools covered by missing-PATH tests', () => {
  const gate = readFileSync(join(repo, 'tools/gate.sh'), 'utf8');
  const list = gate.match(/^require_tools ([\s\S]*?) \|\| exit 1$/m);
  assert.ok(list);
  assert.deepEqual(list[1].replaceAll('\\', '').split(/\s+/).sort(), [...TOOLS].sort());
});
// Given a missing compiler or interpreter, when a language gate starts, then it fails before a build.
for (const [language, tool] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'], ['vb', 'dotnet']]) {
  test(`${language} gate names missing ${tool} and exits 1`, () => {
    const home = mkdtempSync(join(tmpdir(), 'language-prereq-'));
    try {
      const gate = readFileSync(join(repo, language, 'gate.sh'), 'utf8');
      const check = gate.split('\n').find((line) => line.startsWith(`command -v ${tool} `));
      assert.ok(check);
      const result = spawnSync('/bin/bash', ['-c', check], {
        env: { PATH: home }, encoding: 'utf8', timeout: 1000,
      });
      assertGateFailure(result, `MISSING TOOL: ${tool}`);
    } finally {
      rmSync(home, { recursive: true, force: true });
    }
  });
}
// Given no ruff, when the lint baseline checker runs, then the baseline check fails closed.
test('missing ruff fails the lint baseline checker', () => {
  const code = `import runpy, shutil
from pathlib import Path
checker = runpy.run_path('tools/lint/check_lints.py')
shutil.which = lambda name: None
checker['check_ruff'](Path.cwd(), [])
`;
  const result = spawnSync('python3', ['-I', '-c', code], {
    cwd: repo, encoding: 'utf8', timeout: 1000,
  });
  assertGateFailure(result, 'MISSING TOOL: ruff');
});
// Given gnatcheck in its dedicated folder, when startup sets PATH, then the tool is found.
test('startup finds gnatcheck in its dedicated gate-bin folder', () => {
  const home = mkdtempSync(join(tmpdir(), 'gate-gnatcheck-path-'));
  try {
    const bin = join(home, '.local/opt/gnatcheck/gate-bin');
    mkdirSync(bin, { recursive: true });
    writeExecutable(bin, 'gnatcheck', '#!/bin/sh\necho dedicated-gnatcheck\n');
    const gate = readFileSync(join(repo, 'tools/gate.sh'), 'utf8');
    const prefix = gate.slice(0, gate.indexOf('\nfail()'));
    const result = spawnSync('/bin/bash', ['-c', `${prefix}\ngnatcheck`], {
      env: { HOME: home, PATH: home }, encoding: 'utf8', timeout: 1000,
    });
    assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
    assert.equal(result.stdout.trim(), 'dedicated-gnatcheck');
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
});
function runPinCheck(dir) { return spawnSync(process.execPath, [file, '--check-workflows', dir], { encoding: 'utf8' }); }
function runReleaseCheck(citation, zenodo) {
  const gate = readFileSync(join(repo, 'tools/gate.sh'), 'utf8');
  const marker = 'step "release files: CITATION.cff and .zenodo.json"';
  const start = gate.indexOf(marker);
  assert.notEqual(start, -1, 'the gate defines the release-file check');
  const end = gate.indexOf('\nstep ', start + marker.length);
  assert.notEqual(end, -1, 'the release-file check has a following step');
  const dir = mkdtempSync(join(tmpdir(), 'gate-release-'));
  try {
    writeFileSync(join(dir, 'CITATION.cff'), citation);
    writeFileSync(join(dir, '.zenodo.json'), zenodo);
    return spawnSync('/bin/bash', ['-eu', '-c',
      `step() { :; }\n${gate.slice(start, end)}`], {
      cwd: dir, encoding: 'utf8', timeout: 1000,
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
for (const [name, mutate, status] of [
  ['real release files pass', () => {}, 0],
  ['filled CFF doi fails', (data) => { data.citation += '\ndoi: "10.1234/example"\n'; }, 1],
  ['filled Zenodo doi fails', (data) => { data.zenodo.doi = '10.1234/example'; }, 1],
  ['filled CFF orcid fails', (data) => { data.citation += '\n    orcid: "0000-0000-0000-0000"\n'; }, 1],
  ['filled CFF release date fails', (data) => { data.citation += '\ndate-released: "2026-12-04"\n'; }, 1],
  ['filled Zenodo publication date fails', (data) => { data.zenodo.publication_date = '2026-12-04'; }, 1],
  ['filled second creator orcid fails', (data) => {
    data.zenodo.creators.push({ name: 'Example', orcid: '0000-0000-0000-0000' });
  }, 1],
  ['mismatched titles fail', (data) => { data.zenodo.title = 'different'; }, 1],
  ['wrong Zenodo license fails', (data) => { data.zenodo.license = 'MIT'; }, 1],
  ['wrong CFF license fails', (data) => {
    data.citation = data.citation.replace('license: "MIT OR Apache-2.0"', 'license: "MIT"');
  }, 1],
  ['wrong CFF version fails', (data) => {
    data.citation = data.citation.replace('cff-version: 1.2.0', 'cff-version: 1.1.0');
  }, 1],
  ['explicit empty CFF owner fields pass', (data) => {
    data.citation += '\norcid: ""\ndoi: ""\ndate-released: ""\n';
  }, 0],
  ['malformed Zenodo JSON fails', (data) => { data.rawZenodo = '{'; }, 1],
]) {
  test(`release files: ${name}`, () => {
    const data = {
      citation: readFileSync(join(repo, 'CITATION.cff'), 'utf8'),
      zenodo: JSON.parse(readFileSync(join(repo, '.zenodo.json'), 'utf8')),
    };
    mutate(data);
    const result = runReleaseCheck(data.citation, data.rawZenodo ?? JSON.stringify(data.zenodo));
    assert.equal(result.status, status, `${result.stdout}${result.stderr}`);
    assert.equal(result.error, undefined);
  });
}
test('ci runs the gate on push and pull request with pinned actions', () => {
  const text = readFileSync(join(repo, '.github/workflows/ci.yml'), 'utf8');
  assert.match(text, /^name: gate$/m);
  assert.match(text, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(text, /^permissions:\n  contents: read$/m);
  assert.match(text, /^jobs:\n  gate:\n    runs-on: ubuntu-24\.04$/m);
  assert.match(text, /bash \.github\/workflows\/gate-setup\.sh[\s\S]*node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*nice -n 10 tools\/gate\.sh/);
  assert.deepEqual(checkWorkflowPins(join(repo, '.github/workflows')), []);
});
const GATE_IMAGE = 'ghcr.io/ricemath/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9';
test('the gate job runs in the shared gate image by its sha256 digest', () => {
  const text = readFileSync(join(repo, '.github/workflows/ci.yml'), 'utf8');
  assert.match(text, /^    container:\n      image: (\S+)$/m);
  assert.equal(text.match(/^\s+image: (\S+)$/m)[1], GATE_IMAGE);
  assert.match(text, /ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}$/m);
  assert.doesNotMatch(text, /^\s+image: ghcr\.io\/ricemath\/ricemath-gate:/m);
});
test('the gate checkout has full history and the safe.directory line', () => {
  const text = readFileSync(join(repo, '.github/workflows/ci.yml'), 'utf8');
  assert.match(text, /uses: actions\/checkout@[0-9a-f]{40} # v7\.0\.1\n\s+with:\n\s+fetch-depth: 0\n/);
  assert.match(text, /^      - run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m);
});
test('the gate job installs no tool with apt, rustup, npm, pip or go', () => {
  const text = readFileSync(join(repo, '.github/workflows/ci.yml'), 'utf8');
  assert.doesNotMatch(text, /setup-node|setup-go|rustup (toolchain|default|component)|apt-get/);
});
test('gate-setup.sh installs no tool and only fetches crates', () => {
  const setup = readFileSync(join(repo, '.github/workflows/gate-setup.sh'), 'utf8');
  assert.doesNotMatch(setup, /apt-get|\bapt install|rustup|npm (install|i) |pip3? install|go install|--user|sudo/);
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
  assert.match(setup, /cargo fetch --locked --manifest-path/);
});
for (const [name, action, status] of [
  ['an unpinned uses line fails', 'actions/checkout@v4', 1],
  ['a pinned uses line passes',
    'actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2', 0],
  ['a folder with no workflow passes', null, 0],
]) {
  test(`${name} the workflow pin check`, () => {
    const dir = mkdtempSync(join(tmpdir(), 'gate-wf-'));
    try {
      if (action) writeFileSync(join(dir, 'ci.yml'), `jobs:\n  a:\n    steps:\n      - uses: ${action}\n`);
      const result = runPinCheck(dir);
      assert.equal(result.status, status, `${result.stdout}${result.stderr}`);
      if (status) assert.match(result.stderr, /actions\/checkout@v4/);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
}
function runPackageCheck(list, exitCode) {
  const gate = readFileSync(join(repo, 'tools/gate.sh'), 'utf8');
  const marker = 'step "crates.io package: file list and size"';
  const start = gate.indexOf(marker);
  assert.notEqual(start, -1, 'the gate defines the crates.io package check');
  const end = gate.indexOf('\nstep ', start + marker.length);
  assert.notEqual(end, -1, 'the crates.io package check has a following step');
  const dir = mkdtempSync(join(tmpdir(), 'gate-package-'));
  try {
    const bin = join(dir, 'bin');
    mkdirSync(bin);
    writeFileSync(join(dir, 'list.txt'), list.map((path) => `${path}\n`).join(''));
    writeExecutable(bin, 'cargo', `#!/bin/sh\ncat "${join(dir, 'list.txt')}"\nexit ${exitCode}\n`);
    writeFileSync(join(dir, 'Cargo.toml'), '[package]\n');
    return spawnSync('/bin/bash', ['-eu', '-c', `step() { :; }\n${gate.slice(start, end)}`], {
      cwd: dir, encoding: 'utf8', timeout: 5000,
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
let packageList;
function repositoryPackageList() {
  if (!packageList) {
    const result = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
      cwd: repo, encoding: 'utf8', timeout: 30000,
    });
    assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
    packageList = result.stdout.split('\n').filter(Boolean);
  }
  return [...packageList];
}
for (const [name, mutate, exitCode, status, message] of [
  ['the list of this repository passes', (list) => list, 0, 0, /crates\.io package: \d+ files, archive \d+ bytes/],
  ['an extra path fails', (list) => [...list, 'tools/gate.sh'], 0, 1, /not allowed in the package: tools\/gate\.sh/],
  ['a list without LICENSE-MIT fails', (list) => list.filter((path) => path !== 'LICENSE-MIT'), 0, 1,
    /required file missing from the package: LICENSE-MIT/],
  ['a failing cargo fails', (list) => list, 1, 1, /cargo package --list failed \(exit 1\)/],
]) {
  test(`crates.io package: ${name}`, () => {
    const result = runPackageCheck(mutate(repositoryPackageList()), exitCode);
    assert.equal(result.error, undefined);
    assert.equal(result.status, status, `${result.stdout}${result.stderr}`);
    assert.match(`${result.stdout}${result.stderr}`, message);
  });
}
function checkReleaseWorkflow(text) {
  assert.match(text, /^name: release$/m);
  assert.match(text, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n/m);
  assert.equal(text.match(/^on:/gm).length, 1);
  assert.match(text, /^permissions:\n  contents: read\n/m);
  assert.doesNotMatch(text, /pull_request|schedule/);
  assert.doesNotMatch(text, /secrets\./);
  assert.equal(text.match(/CARGO_REGISTRY_TOKEN/g)?.length, 1);
  const [, check, publish] = text.split(/^  (?=check:|publish-crate:)/m);
  assert.ok(check.startsWith('check:') && publish.startsWith('publish-crate:'));
  assert.match(check, /^    runs-on: ubuntu-24\.04$/m);
  assert.doesNotMatch(check, /id-token|environment:/);
  assert.doesNotMatch(check, /tools\/gate\.sh/);
  assert.match(check, /cargo test --workspace --locked --release[\s\S]*test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"[\s\S]*cargo package --locked/);
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    runs-on: ubuntu-24\.04$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^      contents: read\n      id-token: write$/m);
  assert.match(publish, /id: exists[\s\S]*index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}[\s\S]*found=true[\s\S]*found=false/);
  assert.match(publish, /id: auth\n\s+if: steps\.exists\.outputs\.found == 'false'\n\s+uses: rust-lang\/crates-io-auth-action@/);
  assert.match(publish, /- run: cargo publish --locked\n\s+if: steps\.exists\.outputs\.found == 'false'\n\s+env:\n\s+CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/m);
  const uses = text.match(/uses: .*/g);
  assert.ok(uses.length >= 4);
  for (const line of uses) assert.match(line, /^uses: [^@\s]+@[0-9a-f]{40} # \S+$/);
}
test('release workflow publishes on a v tag with trusted publishing and no stored token', () => {
  checkReleaseWorkflow(readFileSync(join(repo, '.github/workflows/release.yml'), 'utf8'));
});
test('release workflow check fails on a secret, id-token in the check job, or a kept environment', () => {
  const text = readFileSync(join(repo, '.github/workflows/release.yml'), 'utf8');
  const secret = text.replace('      - run: cargo fetch --locked\n',
    '      - run: cargo fetch --locked\n        env:\n          TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n');
  const idInCheck = text.replace('    runs-on: ubuntu-24.04\n    steps:\n',
    '    runs-on: ubuntu-24.04\n    permissions:\n      contents: read\n      id-token: write\n    steps:\n');
  const keptEnvironment = text.replace('    environment: crates-io\n', '');
  for (const mutated of [secret, idInCheck, keptEnvironment]) {
    assert.notEqual(mutated, text);
    assert.throws(() => checkReleaseWorkflow(mutated));
  }
});
test('repository and c-release select the same Rust toolchain', () => {
  const config = readFileSync(join(repo, 'rust-toolchain.toml'), 'utf8');
  const workflow = readFileSync(join(repo, '.github/workflows/c-release.yml'), 'utf8');
  const channel = config.match(/^channel = "([^"]+)"$/m);
  const ci = workflow.match(/^\s+toolchain: (\d\S*)$/m);
  assert.ok(channel, 'repository declares a Rust channel');
  assert.ok(ci, 'c-release declares a Rust toolchain');
  assert.equal(channel[1], ci[1]);
});
test('release-ci calls no workflow of another repository', () => {
  const text = readFileSync(join(repo, '.github/workflows/release-ci.yml'), 'utf8');
  assert.doesNotMatch(text, /uses: ricemath\//);
  assert.deepEqual(checkWorkflowPins(join(repo, '.github/workflows')), []);
});
for (const override of [false, true]) {
  test(`shared JavaScript tools precede system tools (override=${override})`, () => {
    const home = mkdtempSync(join(tmpdir(), 'gate-js-path-'));
    try {
      const tools = join(home, override ? 'custom-tools' : '.local/share/ricemath-js-tools');
      const sharedBin = join(tools, 'node_modules/.bin');
      const systemBin = join(home, 'bin');
      mkdirSync(sharedBin, { recursive: true });
      mkdirSync(systemBin);
      writeExecutable(sharedBin, 'eslint', '#!/bin/sh\necho shared-eslint\n');
      writeExecutable(systemBin, 'eslint', '#!/bin/sh\necho obsolete-eslint\nexit 2\n');
      const gate = readFileSync(join(repo, 'tools/gate.sh'), 'utf8');
      const prefix = gate.slice(0, gate.indexOf('\nfail()'));
      const result = spawnSync('/bin/bash', ['-c', `${prefix}\neslint`], {
        env: { HOME: home, PATH: systemBin, ...(override ? { RICEMATH_JS_TOOLS: tools } : {}) },
        encoding: 'utf8', timeout: 1000,
      });
      assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
      assert.equal(result.stdout.trim(), 'shared-eslint');
    } finally {
      rmSync(home, { recursive: true, force: true });
    }
  });
}
test('XLL sources compile with the gate warning flags', () => {
  const dir = mkdtempSync(join(tmpdir(), 'gate-xll-'));
  try {
    const gate = readFileSync(join(repo, 'tools/gate.sh'), 'utf8');
    const flags = gate.match(/^XLL_FLAGS="([^"]+)"$/m);
    assert.ok(flags, 'the gate defines the XLL warning flags');
    for (const source of ['excel-xll/src/xll.c', 'excel-xll/tests/harness.c']) {
      const result = spawnSync('x86_64-w64-mingw32-gcc', [
        ...flags[1].split(/\s+/), '-c', source, '-o', join(dir, 'check.o'),
      ], { cwd: repo, encoding: 'utf8', timeout: 30000 });
      assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
test('Wine receives an absolute Windows path for LoadLibraryW', () => {
  const home = mkdtempSync(join(tmpdir(), 'gate wine path-'));
  try {
    const bin = join(home, 'bin');
    mkdirSync(bin);
    writeExecutable(bin, 'wine', '#!/bin/sh\nprintf "%s\\n" "$@"\n');
    const gate = readFileSync(join(repo, 'tools/gate.sh'), 'utf8');
    const start = gate.indexOf('step "XLL: UDF harness under wine"');
    const end = gate.indexOf('\nxll_time', start);
    assert.ok(start >= 0 && end > start);
    const result = spawnSync('/bin/bash', ['-c', `step() { :; }\n${gate.slice(start, end)}`], {
      cwd: home, env: { HOME: home, PATH: bin }, encoding: 'utf8', timeout: 1000,
    });
    assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
    const args = result.stdout.trim().split('\n');
    assert.deepEqual(args, ['target/xll/harness.exe',
      `Z:${home.replaceAll('/', '\\')}\\target\\xll\\ricemath_fluid_friction.xll`,
      'target/wasm/fixture_results.tsv', 'tests/fixtures']);
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
});
test('XLL linker flags include compiler runtime support in the binary', () => {
  const dir = mkdtempSync(join(tmpdir(), 'gate-xll-runtime-'));
  try {
    const gate = readFileSync(join(repo, 'tools/gate.sh'), 'utf8');
    const flags = gate.match(/^XLL_FLAGS="([^"]+)"$/m);
    assert.ok(flags);
    const exe = join(dir, 'runtime.exe');
    const result = spawnSync('x86_64-w64-mingw32-gcc', [
      ...flags[1].split(/\s+/), '-shared', '-x', 'c', '-', '-o', exe,
    ], { cwd: repo, encoding: 'utf8', timeout: 30000,
      input: 'void _Unwind_Resume(void *p);\nvoid resume(void *p);\n' +
        'void resume(void *p) { _Unwind_Resume(p); }\n' });
    assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
    assert.equal(readFileSync(exe).includes(Buffer.from('libgcc_s_seh-1.dll')), false,
      'Wine must not need a separately deployed GCC runtime DLL');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
// Given the local gate and release CI, when Rust selects a toolchain, then both use
// the same pinned version so installed cross targets belong to the compiler in use.
test('local Rust toolchain matches the release CI pin', () => {
  const local = readFileSync(join(repo, 'rust-toolchain.toml'), 'utf8');
  const workflow = readFileSync(join(repo, '.github/workflows/c-release.yml'), 'utf8');
  const pinned = workflow.match(/^\s+toolchain: (\d\S*)$/m);
  assert.ok(pinned, 'release CI defines a pinned Rust toolchain');
  assert.match(local, new RegExp(`^channel = "${escapeRegExp(pinned[1])}"$`, 'm'));
});
// Given a workflow that names a retired macOS runner, when the workflow check runs,
// then it fails on that line, and the current runner names pass.
test('the workflow check rejects retired macOS runners and accepts current ones', () => {
  const dir = mkdtempSync(join(tmpdir(), 'gate-runners-'));
  try {
    writeFileSync(join(dir, 'bad.yml'), '        os: macos-13\n');
    writeFileSync(join(dir, 'bad2.yml'), '        os: macos-14\n');
    const bad = checkWorkflowPins(dir);
    assert.equal(bad.length, 2);
    assert.match(bad[0], /retired runner: os: macos-13/);
    rmSync(join(dir, 'bad.yml'));
    rmSync(join(dir, 'bad2.yml'));
    writeFileSync(join(dir, 'good.yml'), '        os: macos-15-intel\n        os: macos-15\n');
    assert.deepEqual(checkWorkflowPins(dir), []);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
