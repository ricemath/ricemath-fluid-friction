#!/usr/bin/env bash
# Quick local run of the XLL build and harness steps of tools/gate.sh.
set -e
nice -n 10 cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-fluid-friction-capi 2>&1 | tail -2
F="-std=c11 -O2 -static-libgcc -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
L=target/x86_64-pc-windows-gnu/release/libricemath_fluid_friction_capi.a
N="-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt"
mkdir -p target/xll
# shellcheck disable=SC2086
x86_64-w64-mingw32-gcc $F -shared excel-xll/src/xll.c $L $N -o target/xll/ricemath_fluid_friction.xll
# shellcheck disable=SC2086
x86_64-w64-mingw32-gcc $F excel-xll/tests/harness.c $L $N -o target/xll/harness.exe
ls target/wasm/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" timeout 300 wine target/xll/harness.exe "Z:${PWD//\//\\}\\target\\xll\\ricemath_fluid_friction.xll" target/wasm/fixture_results.tsv tests/fixtures 2>&1 | tail -15
