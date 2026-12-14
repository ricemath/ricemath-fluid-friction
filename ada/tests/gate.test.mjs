import assert from 'node:assert/strict';
import { mkdtempSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';

const script = new URL('../gate.sh', import.meta.url).pathname;
function run(tools = {}) {
  const bin = mkdtempSync(join(tmpdir(), 'ada-gate-'));
  for (const utility of ['sed', 'head', 'grep', 'find']) {
    symlinkSync(`/usr/bin/${utility}`, join(bin, utility));
  }
  for (const [name, body] of Object.entries(tools)) {
    writeFileSync(join(bin, name), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
  }
  return spawnSync('/bin/bash', [script], {
    env: { PATH: bin }, encoding: 'utf8', timeout: 5000,
  });
}

test('without gprbuild every optional Ada step reports its skip', () => {
  const result = run();
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(result.stdout.match(/^SKIPPED: .*$/gm), [
    'SKIPPED: gprbuild', 'SKIPPED: gnatformat', 'SKIPPED: gnatcheck',
    'SKIPPED: gnatprove', 'SKIPPED: aunit',
  ]);
});

test('an installed Ada compiler failure fails the gate', () => {
  const result = run({ gprbuild: 'exit 23' });
  assert.equal(result.status, 23, result.stderr);
  assert.doesNotMatch(result.stdout, /SKIPPED: gprbuild/);
});

test('missing AUnit skips only the AUnit build', () => {
  const result = run({ gprbuild: 'exit 0', gprls: 'exit 1' });
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /^SKIPPED: aunit$/m);
  assert.doesNotMatch(result.stdout, /SKIPPED: gprbuild/);
});

for (const tool of ['gnatformat', 'gnatcheck', 'gnatprove']) {
  test(`an installed ${tool} failure fails the gate`, () => {
    const result = run({ gprbuild: 'exit 0', [tool]: 'exit 23' });
    assert.equal(result.status, 23, result.stderr);
    assert.doesNotMatch(result.stdout, new RegExp(`SKIPPED: ${tool}`));
  });
}

test('AUnit compilation errors are not mistaken for missing AUnit', () => {
  const result = run({
    gprbuild: 'case "$*" in *--implicit-with=aunit*RICEMATH_ADA_MODE=tests*) exit 23;; *) exit 0;; esac',
    gprls: 'exit 0',
  });
  assert.equal(result.status, 23, result.stderr);
  assert.doesNotMatch(result.stdout, /SKIPPED: aunit/);
});
