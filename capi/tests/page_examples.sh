#!/bin/sh
# Runs each C example of docs/c-api.md that has no main and compares its output with the block after it.
# Usage: capi/tests/page_examples.sh <library.a> <work dir>
set -eu
lib=$1; dir=$2; mkdir -p "$dir"
rm -f "$dir/page_examples.expected"
awk -v src="$dir/page_examples.c" -v expf="$dir/page_examples.expected" '
  BEGIN { print "#include \"ricemath_fluid_friction.h\"\n#include <stdio.h>\nint main(void)\n{\n int32_t status = 0; double out = 0.0; float out32 = 0.0f;\n (void)status; (void)out; (void)out32;" > src }
  /^```c$/ && !fence { fence = 1; buf = ""; hasmain = 0; next }
  /^```text$/ && !fence && armed { fence = 2; next }
  /^```$/ && fence { if (fence == 1) { cand = (hasmain == 0 && buf != "") } fence = 0; armed = 0; next }
  fence == 1 { buf = buf $0 "\n"; if ($0 ~ /int main/) hasmain = 1; next }
  fence == 2 { print $0 >> expf; next }
  /^Prints:$/ { if (cand) { printf " {\n%s }\n", buf >> src; armed = 1; cand = 0 } next }
  END { print " return 0;\n}" >> src }
' docs/c-api.md
test -s "$dir/page_examples.expected"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include "$dir/page_examples.c" "$lib" -ldl -lpthread -lm -o "$dir/page_examples"
"$dir/page_examples" > "$dir/page_examples.actual"
diff -u "$dir/page_examples.expected" "$dir/page_examples.actual"
