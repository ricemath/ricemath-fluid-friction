#!/usr/bin/env bash
# Install the Python source package with no built C library, then replay the fixture rows on it.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
# The package must carry the C functions in the pyo3 module file: a missing _lib/ or a missing
# C library must not matter.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <sdist folder> <results file>" >&2; exit 2; }
fail() { printf 'sdist check: ERROR: %s\n' "$*" >&2; exit 1; }
for tool in python3 maturin; do
  command -v "$tool" >/dev/null 2>&1 || { printf 'MISSING TOOL: %s\n' "$tool" >&2; exit 1; }
done
ROOT=$(cd "${BASH_SOURCE[0]%/*}/../.." && pwd)
SDIST_DIR=$(cd "$1" && pwd)
RESULTS=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
[ -f "$RESULTS" ] || fail "results file $RESULTS is missing"
ARCHIVE=$(find "$SDIST_DIR" -maxdepth 1 -name 'pyrmathfluidfriction-*.tar.gz' | sort)
[ "$(printf '%s\n' "$ARCHIVE" | grep -c .)" = 1 ] || fail "expected one source package in $SDIST_DIR, found: $ARCHIVE"
unset RICEMATH_FLUID_FRICTION_LIB PYTHONPATH
WORK=$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")
trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$WORK"' EXIT
python3 -m venv --system-site-packages "$WORK/venv"
if [ -x "$WORK/venv/bin/python" ]; then PY="$WORK/venv/bin/python"; else PY="$WORK/venv/Scripts/python"; fi
# Unpack the archive: the package keeps vendor/ out, and [patch.crates-io] needs the checked copy of
# ricemath-core until version 0.1.3 is published, so put it in the unpacked tree before any build.
mkdir "$WORK/src" "$WORK/wheels"
python3 -I -m tarfile -e "$ARCHIVE" "$WORK/src"
PKG=$(find "$WORK/src" -mindepth 1 -maxdepth 1 -type d | head -n 1)
mkdir -p "$PKG/vendor/generated"
cp -R "$ROOT/vendor/generated/num-core" "$PKG/vendor/generated/num-core"
if "$PY" -c 'import maturin' >/dev/null 2>&1; then
  "$PY" -m pip install --quiet --no-deps --no-build-isolation "$PKG"
else
  # maturin is a program only: build the wheel from the unpacked archive and install that.
  (cd "$PKG" && maturin build --release --offline -i "$PY" --out "$WORK/wheels")
  "$PY" -m pip install --quiet --no-deps --no-index --find-links "$WORK/wheels" pyrmathfluidfriction
fi
mkdir "$WORK/run"
cd "$WORK/run"
INSTALLED=$("$PY" -I -c 'import importlib.util as u; s = u.find_spec("pyrmathfluidfriction"); print(s.submodule_search_locations[0])')
case "$INSTALLED" in "$WORK"/venv/*) ;; *) fail "package found at $INSTALLED, not in the new environment" ;; esac
[ ! -e "$INSTALLED/_lib" ] || fail "$INSTALLED/_lib exists in the install"
# The ctypes layer must load the pyo3 module file: no C library is set and none is built.
"$PY" -I - <<'PYCHECK' || fail "the ctypes layer did not load the module file"
import importlib.util
import sys

import pyrmathfluidfriction._native as native

spec = importlib.util.find_spec("pyrmathfluidfriction._native_pyo3")
assert spec is not None and spec.origin, "no pyo3 module file"
library = native.load()
assert library._name == spec.origin, (library._name, spec.origin)
print("ctypes layer loaded", library._name, file=sys.stderr)
PYCHECK
PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_FRICTION_RESULTS="$RESULTS" \
  "$PY" -m pytest -q -p no:cacheprovider --rootdir . "$ROOT/python/tests/test_replay.py"
