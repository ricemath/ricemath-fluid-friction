#!/usr/bin/env bash
# Visual Basic gate: builds the example and the test program over the C# assembly, runs both and
# compares the example with the page vb/README.md.
set -euo pipefail
here="${BASH_SOURCE[0]}"
case "$here" in */*) here="${here%/*}" ;; *) here=. ;; esac
cd "$here/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

fail() {
  echo "Visual Basic gate FAILED: $*" >&2
  exit 1
}

command -v python3 >/dev/null 2>&1 || fail "python3 is not installed"

echo "Visual Basic: build the C library"
cargo build --release --offline --locked -p ricemath-fluid-friction-capi
lib="$PWD/target/release/libricemath_fluid_friction_capi.so"
[ -f "$lib" ] || fail "$lib was not built"

# The replay data is in the repository (tests/fixtures and tests/data); no command of the C# step writes it.
out="$PWD/target/vb"
nosrc="$out/nosrc"
mkdir -p "$out" "$nosrc"

echo "Visual Basic: the example of the page is the file of the example project"
python3 -I - vb/README.md vb/example/Program.vb "$out/expected.txt" <<'PY'
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text()
section = text.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```vb\n(.*?)```", section, re.DOTALL)
want = re.search(r"Output:\n\n```text\n(.*?)```", section, re.DOTALL)
if not code or not want:
    sys.exit("vb/README.md: the Example section has no vb block or no output block")
if code.group(1) != Path(sys.argv[2]).read_text():
    sys.exit("vb/README.md: the vb block differs from " + sys.argv[2])
Path(sys.argv[3]).write_text(want.group(1))
PY

for p in vb/tests/RiceMath.FluidFriction.Vb.Tests.vbproj vb/example/Example.vbproj; do
  echo "Visual Basic: build $p"
  dotnet build "$p" -c Release -warnaserror "-p:RestoreSources=$nosrc"
done

export RICEMATH_FLUID_FRICTION_LIB="$lib"

echo "Visual Basic: tests"
dotnet run --no-build -c Release --project vb/tests/RiceMath.FluidFriction.Vb.Tests.vbproj

echo "Visual Basic: example of the page"
dotnet run --no-build -c Release --project vb/example/Example.vbproj > "$out/actual.txt"
diff "$out/expected.txt" "$out/actual.txt" || fail "the output of the example differs from the page"
echo "Visual Basic: gate ok"
