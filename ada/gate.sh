#!/usr/bin/env bash
# Optional Ada tools are checked here. Installed tools must pass.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }

ADA_BUILD="$PWD/target/ada"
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
  (cd ada; gnatcheck -P ricemath_fluid_friction.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD" -rules -from=gnatcheck.rules)
fi

step "Ada: gnatprove level 2, silver, on the SPARK units"
if ada_tool gnatprove; then
  (cd ada; gnatprove -P ricemath_fluid_friction.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD" --level=2 --mode=all --warnings=error --checks-as-errors=on -j2)
fi

step "Ada: AUnit tests for Float and Long_Float"
if command -v gprbuild >/dev/null 2>&1 && command -v gprls >/dev/null 2>&1 &&
   gprls -P aunit >/dev/null 2>&1; then
  (cd ada; gprbuild -j2 -p -P ricemath_fluid_friction_tests.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD")
  "$ADA_BUILD/bin/test_runner"
else
  echo "SKIPPED: aunit"
fi

step "Ada: the build left no object file under ada/"
test -z "$(find ada \( -name '*.o' -o -name '*.ali' -o -name '*.bexch' -o -name obj -o -name lib -o -name alire \) -print)" || fail "Ada build left files under ada/"
