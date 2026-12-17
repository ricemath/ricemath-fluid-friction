#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
# Compared output must stay plain. A set FORCE_COLOR overrides NO_COLOR.
unset FORCE_COLOR
export NO_COLOR=1
export CARGO_TERM_COLOR=never
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$HOME/.local/rlang/bin:$JS_TOOLS/node_modules/.bin:$HOME/.cargo/bin:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin:$HOME/perl5/bin:$PATH:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
cd "${BASH_SOURCE[0]%/*}/.."
ESLINT=eslint
PRETTIER=prettier
TSC=tsc
if [ -x "$JS_TOOLS/node_modules/.bin/eslint" ]; then ESLINT="$JS_TOOLS/node_modules/.bin/eslint"; fi
if [ -x "$JS_TOOLS/node_modules/.bin/prettier" ]; then PRETTIER="$JS_TOOLS/node_modules/.bin/prettier"; fi
if [ -x "$JS_TOOLS/node_modules/.bin/tsc" ]; then TSC="$JS_TOOLS/node_modules/.bin/tsc"; fi
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

for tool in aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cppcheck fpm g++ gcc gfortran go gofumpt goimports golangci-lint maturin node perl perlcritic perltidy prove python3 qemu-aarch64 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
step() { printf '\n== %s\n' "$*"; }
step "Fortran: fpm build and tests replay the cases (fortran/)"
cargo build --offline --locked $J --release -p ricemath-fluid-friction-capi
(
  cd fortran
  export LIBRARY_PATH="$OLDPWD/target/release${LIBRARY_PATH:+:$LIBRARY_PATH}"
  export LD_LIBRARY_PATH="$OLDPWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
  export RICEMATH_FIXTURES="$OLDPWD/tests/fixtures"
  fpm test --profile release --build-dir "$OLDPWD/target/fortran"
  fpm run --profile release --build-dir "$OLDPWD/target/fortran" --example pipe_example
)
printf '\nGATE GREEN\n'

