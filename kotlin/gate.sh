#!/usr/bin/env bash
# Kotlin package gate: builds the Java layer and the Kotlin layer, runs the tests and the example of the page.
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || dirname "$(dirname "$(readlink -f "$0")")")"

command -v kotlinc >/dev/null 2>&1 || { echo "MISSING TOOL: kotlinc" >&2; exit 1; }

fail() {
  echo "Kotlin gate FAILED: $*" >&2
  exit 1
}

command -v javac >/dev/null 2>&1 || { echo "MISSING TOOL: javac" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "MISSING TOOL: java" >&2; exit 1; }
command -v python3 >/dev/null 2>&1 || { echo "MISSING TOOL: python3" >&2; exit 1; }
kotlinc_real="$(readlink -f "$(command -v kotlinc)")"
stdlib="$(dirname "$kotlinc_real")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || fail "kotlin-stdlib.jar is not in $(dirname "$kotlinc_real")/../lib"

echo "Kotlin: the generated files match the generator"
python3 -I tools/gen_kotlin.py --check || fail "tools/gen_kotlin.py --check found a difference; run python3 tools/gen_kotlin.py"

echo "Kotlin: build the C library"
cargo build --release --offline --locked -p ricemath-fluid-friction-capi
lib="$PWD/target/release/libricemath_fluid_friction_capi.so"
[ -f "$lib" ] || fail "$lib was not built"

# The replay data is in the repository (tests/fixtures and tests/data); no command of the Java step writes it.
out=target/kotlin
mkdir -p "$out/java" "$out/classes" "$out/example"

echo "Kotlin: compile the Java sources"
javac --release 22 -d "$out/java" java/src/main/java/com/ricemath/fluidfriction/*.java

echo "Kotlin: compile the Kotlin sources and the tests"
kdir=kotlin/src/main/kotlin/com/ricemath/fluidfriction/kotlin
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" "$kdir"/*.kt kotlin/src/test/kotlin/*.kt

cp_run="$out/classes:$out/java:$stdlib"
run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.fluid-friction.lib="$lib" -cp "$1" "${@:2}"
}

for t in coverage replay errors page; do
  echo "Kotlin: test $t"
  run "$cp_run" com.ricemath.fluidfriction.kotlin.TestMainKt "$t"
done

echo "Kotlin: example of the page"
python3 -I - kotlin/README.md "$out/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text()
section = text.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```kotlin\n(.*?)```", section, re.DOTALL)
want = re.search(r"Output:\n\n```text\n(.*?)```", section, re.DOTALL)
if not code or not want:
    sys.exit("kotlin/README.md: the Example section has no kotlin block or no output block")
Path(sys.argv[2], "Example.kt").write_text(code.group(1))
Path(sys.argv[2], "expected.txt").write_text(want.group(1))
PY
kotlinc -Werror -jvm-target 22 -cp "$out/classes:$out/java" -d "$out/example" "$out/example/Example.kt"
run "$out/example:$cp_run" ExampleKt > "$out/example/actual.txt"
diff "$out/example/expected.txt" "$out/example/actual.txt" || fail "the output of the example differs from the page"
echo "Kotlin: gate ok"
