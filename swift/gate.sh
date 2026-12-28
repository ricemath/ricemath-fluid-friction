#!/usr/bin/env bash
# Swift package gate: builds the C library and the package, runs the tests and the example of the page.
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || dirname "$(dirname "$(readlink -f "$0")")")"

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

fail() {
  echo "Swift gate FAILED: $*" >&2
  exit 1
}

command -v python3 >/dev/null 2>&1 || fail "python3 is not installed"

echo "Swift: the generated files match the generator"
python3 -I tools/gen_swift.py --check || fail "tools/gen_swift.py --check found a difference; run python3 tools/gen_swift.py"

echo "Swift: build the C library"
cargo build --release --offline --locked -p ricemath-fluid-friction-capi
lib_dir="$PWD/target/release"
[ -f "$lib_dir/libricemath_fluid_friction_capi.so" ] || fail "$lib_dir/libricemath_fluid_friction_capi.so was not built"

# The replay data is in the repository (tests/fixtures and tests/data); no command of the Java step writes it.
out="$PWD/target/swift"
mkdir -p "$out"
link=(-Xswiftc -warnings-as-errors -Xlinker -L"$lib_dir" -Xlinker -rpath -Xlinker "$lib_dir")

echo "Swift: build"
swift build --package-path swift --scratch-path "$out" "${link[@]}" 2>&1 | tee "$out/build.log"

echo "Swift: tests"
swift test --package-path swift --scratch-path "$out" "${link[@]}" 2>&1 | tee "$out/test.log"
if grep -q "error:" "$out/test.log"; then fail "the test run printed an error"; fi
if grep -qi "skipped" "$out/test.log"; then fail "a test was skipped"; fi
count="$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\{0,1\}, with 0 failures (0 unexpected).*/\1/p' "$out/test.log" | tail -1)"
[ -n "$count" ] || fail "no line 'Executed N tests, with 0 failures' in the test output"
[ "$count" -gt 0 ] || fail "no test was executed"
echo "Swift: $count tests executed"

echo "Swift: example of the page"
mkdir -p "$out/example"
python3 -I - swift/README.md "$out/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text()
section = text.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```swift\n(.*?)```", section, re.DOTALL)
want = re.search(r"Output:\n\n```text\n(.*?)```", section, re.DOTALL)
if not code or not want:
    sys.exit("swift/README.md: the Example section has no swift block or no output block")
Path(sys.argv[2], "main.swift").write_text(code.group(1))
Path(sys.argv[2], "expected.txt").write_text(want.group(1))
PY
diff "$out/example/main.swift" swift/Sources/RiceMathFluidFrictionExample/main.swift \
  || fail "the example of the page differs from the program RiceMathFluidFrictionExample"
LD_LIBRARY_PATH="$lib_dir${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
  "$out/debug/RiceMathFluidFrictionExample" > "$out/example/actual.txt"
diff "$out/example/expected.txt" "$out/example/actual.txt" || fail "the output of the example differs from the page"
echo "Swift: gate ok"
