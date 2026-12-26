#!/usr/bin/env bash
# Optional Ada tools are checked here. Installed tools must pass.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }

if [ "${1:-}" = --self-test ]; then
  node --input-type=module <<'JS'
import assert from 'node:assert/strict';
import { mkdtempSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';

const script = join(process.cwd(), 'ada/gate.sh');
function run(tools = {}) {
  const bin = mkdtempSync(join(tmpdir(), 'ada-gate-'));
  for (const utility of ['sed', 'head', 'grep', 'find']) {
    symlinkSync(`/usr/bin/${utility}`, join(bin, utility));
  }
  for (const [name, body] of Object.entries(tools)) {
    writeFileSync(join(bin, name), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
  }
  return spawnSync('/bin/bash', [script], {
    env: { PATH: bin, HOME: bin }, encoding: 'utf8', timeout: 5000,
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

test('missing AUnit with gprbuild present is an error naming AUnit', () => {
  const result = run({ gprbuild: 'exit 0', gprls: 'exit 1' });
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /AUnit/);
  assert.doesNotMatch(result.stdout, /SKIPPED: aunit/);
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
JS
  exit
fi

ADA_BUILD="$PWD/target/ada"
# The gnatcheck wrapper lives outside the default PATH.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
fi
# Include the system project directory used by packaged AUnit installations.
if [ -d /usr/share/gpr ]; then
  export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr"
fi
ada_tool() {
  if command -v gprbuild >/dev/null 2>&1 && command -v "$1" >/dev/null 2>&1; then return 0; fi
  echo "SKIPPED: $1"
  return 1
}
step "Ada: version in alire.toml equals Cargo.toml"
CARGO_VERSION=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
grep -qx "version = \"$CARGO_VERSION\"" ada/alire.toml || fail "ada/alire.toml version differs from Cargo.toml"
grep -q "Version : constant String := \"$CARGO_VERSION\"" ada/src/ricemath_fluid_friction.ads || fail "Ada Version differs from Cargo.toml"

step "Ada: build with warnings as errors (gprbuild)"
if ada_tool gprbuild; then
  (cd ada; gprbuild -j2 -p -P ricemath_fluid_friction.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD")
fi

step "Ada: gnatformat --check"
if ada_tool gnatformat; then
  (cd ada; gnatformat --check -P ricemath_fluid_friction.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD")
  gnatformat --check --no-project ada/tests/test_runner.adb
fi

step "Ada: gnatcheck"
if ada_tool gnatcheck; then
  gc_status=0
  gc_text=$(cd ada; gnatcheck -P ricemath_fluid_friction.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD" -rules -from=gnatcheck.rules 2>&1) || gc_status=$?
  if [ "$gc_status" -ne 0 ]; then
    if [ -f "$ADA_BUILD/obj/gnatcheck.out" ]; then
      while IFS= read -r line; do printf '%s\n' "$line"; done <"$ADA_BUILD/obj/gnatcheck.out"
    fi
    printf '%s\n' "$gc_text"
  fi
  [ "$gc_status" -eq 0 ] || { echo "gate: ERROR: gnatcheck exit $gc_status" >&2; exit "$gc_status"; }
fi

step "Ada: gnatprove level 2, silver, on the SPARK units"
if ada_tool gnatprove; then
  (cd ada; gnatprove -P ricemath_fluid_friction.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD" --level=2 --mode=all --warnings=error --checks-as-errors=on -j2)
fi

step "Ada: AUnit tests for Float and Long_Float"
if ! command -v gprbuild >/dev/null 2>&1; then
  echo "SKIPPED: aunit"
else
  command -v gprls >/dev/null 2>&1 && gprls -P aunit >/dev/null 2>&1 ||
    fail "AUnit project (aunit.gpr) not found; install AUnit (/usr/share/gpr/aunit.gpr)"
  (cd ada; gprbuild -j2 -p --implicit-with=aunit -P ricemath_fluid_friction.gpr -XRICEMATH_ADA_MODE=tests -XRICEMATH_ADA_BUILD="$ADA_BUILD")
  "$ADA_BUILD/bin/test_runner"
fi

step "Ada: the build left no object file under ada/"
test -z "$(find ada \( -name '*.o' -o -name '*.ali' -o -name '*.bexch' -o -name obj -o -name lib -o -name alire \) -print)" || fail "Ada build left files under ada/"
