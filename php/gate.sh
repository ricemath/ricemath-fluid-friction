#!/usr/bin/env bash
# Gate of the PHP package: generated files are current, the C library builds, each file passes
# php -l, and the tests and the example of the page run with FFI on.
set -euo pipefail
here=${BASH_SOURCE[0]%/*}
[ "$here" != "${BASH_SOURCE[0]}" ] || here=.
cd "$here/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

fail() { echo "php/gate.sh: $*" >&2; exit 1; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || fail "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')"
php -d ffi.enable=1 -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail 'extension_loaded("ffi") is false'

echo "== PHP: generated files are current"
python3 tools/gen_php.py --check || fail "run python3 tools/gen_php.py"
for f in php/src/declarations.h php/src/Method.php php/src/FluidFriction.php; do
  head -n 3 "$f" | grep -q 'DO NOT EDIT' || fail "$f has no DO NOT EDIT in its first 3 lines"
done

echo "== PHP: build the C library"
cargo build --release --offline --locked -p ricemath-fluid-friction-capi
lib="$PWD/target/release/libricemath_fluid_friction_capi.so"
[ -f "$lib" ] || fail "the C library was not built: $lib"
mkdir -p target/php

echo "== PHP: php -l"
for f in $(find php -name '*.php' | sort); do
  php -l "$f" >/dev/null || fail "php -l failed for $f"
done

echo "== PHP: tests and the example of the page"
# The replay reads the same data as the Java replay tests: tests/fixtures and tests/data (no step
# of tools/gate.sh writes them; the files are in the repository).
for t in coverage replay errors loader page; do
  RICEMATH_FLUID_FRICTION_LIB="$lib" php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$t.php"
done
echo "PHP gate ok"
