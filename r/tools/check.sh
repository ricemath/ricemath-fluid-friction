#!/usr/bin/env bash
# Install the R package against the built C library and run its tests.
# Usage: r/tools/check.sh LIBDIR FIXTURES TARGETDIR
# LIBDIR holds libricemath_fluid_friction_capi; FIXTURES is tests/fixtures; TARGETDIR is scratch space.
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$PATH"
libdir=$(cd "$1" && pwd)
fixtures=$(cd "$2" && pwd)
scratch="$3/rlib"
here=$(cd "${BASH_SOURCE[0]%/*}/.." && pwd)
python3 -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$scratch"
mkdir -p "$scratch"
RICEMATH_FLUID_FRICTION_LIBDIR="$libdir" R CMD INSTALL --preclean --no-test-load -l "$scratch" "$here"
cd "$here/tests"
RICEMATH_FLUID_FRICTION_FIXTURES="$fixtures" R_LIBS="$scratch" Rscript -e '
library(testthat)
library(ricemathfluidfriction)
res <- test_dir("testthat", env = new.env(parent = asNamespace("ricemathfluidfriction")),
                reporter = "summary", stop_on_failure = FALSE)
df <- as.data.frame(res)
cat("tests:", nrow(df), "failed:", sum(df$failed), "errors:", sum(df$error), "\n")
if (sum(df$failed) > 0 || any(df$error)) quit(status = 1)
'
