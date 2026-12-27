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
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.cargo/bin:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin:$HOME/perl5/bin:$PATH:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
# A missing program is an error in the gate, not a skip (see tests/tool_present/mod.rs).
export RICEMATH_REPO_TESTS=1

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

for tool in aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cobc cppcheck fpm g++ gcc gfortran go gofumpt goimports golangci-lint maturin node perl perlcritic perltidy prove python3 qemu-aarch64 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
PY_INC=$(python3 -c 'import sysconfig; print(sysconfig.get_paths()["include"])')
[ -f "$PY_INC/Python.h" ] || fail "required Python header Python.h is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
Rscript -e "library(testthat)" >/dev/null 2>&1 || fail "required R package testthat is missing"
[ -d /usr/aarch64-linux-gnu ] || fail "required sysroot /usr/aarch64-linux-gnu is missing"
for tool in eslint prettier; do require_tool "$tool"; done
for package in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$package" ] || fail "required JavaScript package $package is missing under $JS_TOOLS"
done
python3 -I tools/check_core_snapshot.py || fail "vendored ricemath-core differs from its SNAPSHOT"
python3 -I tools/check_core_snapshot.py --self-test || fail "check_core_snapshot self-test failed"
cargo fmt --version >/dev/null || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null || fail "required Rust component clippy is missing"
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "no tracked scratch, build or object file (git ls-files; a copy without git uses its own file list, not target/)"
SCRATCH_RE='(\.orig|\.tmp|\.o|\.so|\.a|\.dll|\.exe|\.class|\.pyc)$|^fortran/.*\.s?mod$|(^|/)\.grok-write-|(^|/)\.scratch[^/]*/|^perl/blib/|^perl/pm_to_blib$|^perl/MYMETA\.|^python/build/|(^|/)obj/'
if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  TRACKED=$(git ls-files)
else
  TRACKED=$(find . -path ./target -prune -o -path ./.git -prune -o -type f -print | sed 's|^\./||')
fi
BAD_SCRATCH=$(printf '%s\n' "$TRACKED" | grep -E "$SCRATCH_RE" || true)
if [ -n "$BAD_SCRATCH" ]; then
  printf '%s\n' "$BAD_SCRATCH"
  fail "tracked scratch, build or object file: remove it with git rm; the files above must not be tracked"
fi

step "workflow actions are pinned by full commit hash; no retired macOS runner (macos-13, macos-14)"
node .github/workflows/gate-prerequisites.mjs --check-workflows .github/workflows

step "action pins: no missing pypa/gh-action-pypi-publish commit, every uses: pin is a 40-character sha (standard-library check, with self-test)"
python3 -I tools/check_action_pins.py --self-test .github/workflows

step "npm.yml: npm-v* tag, environment npm, dry run on manual runs, pins (standard-library check, with self-test)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "wheels.yml: every job that runs pip install sets up its own Python (standard-library check, with self-test)"
python3 -I tools/check_workflow_python.py --self-test
python3 -I tools/check_workflow_python.py .github/workflows/wheels.yml

step "wheels.yml: py-v* trigger, publish job with trusted publishing, pins (standard-library check, with self-test)"
python3 -I - <<'PYWHEELS'
import re
import sys
from pathlib import Path

PIN = re.compile(r"\s*-?\s*uses: [A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+@[0-9a-f]{40} # \S.*")


def check(text):
    head, _, body = text.partition("\njobs:\n")
    parts = re.split(r"^  (\w[\w-]*):$", body, flags=re.M)
    jobs = dict(zip(parts[1::2], parts[2::2]))
    if "publish" not in jobs:
        return ["no publish job"]
    pub = jobs["publish"]
    tags = re.findall(r"^    tags: \[(.*)\]$", head, re.M)
    tag_list = [t.strip().strip("\"'") for t in tags[0].split(",")] if len(tags) == 1 else None
    needs = re.search(r"^    needs: \[(.*)\]$", pub, re.M)
    needed = [item.strip() for item in needs.group(1).split(",")] if needs else []
    # A job whose artifacts are all named extra-* is never published: publish need not wait for it.
    artifact_names = {n: re.findall(r"^          name: (.+)$", j, re.M) for n, j in jobs.items()}
    builds = [
        name for name in jobs
        if name != "publish"
        and not (artifact_names[name] and all(a.startswith("extra-") for a in artifact_names[name]))
    ]
    checks = {
        "the only tag trigger must be py-v*": tag_list == ["py-v*"],
        "workflow_dispatch trigger missing": bool(re.search(r"^  workflow_dispatch:", head, re.M)),
        "id-token outside a job": "id-token" not in head,
        "no build job": bool(builds),
        "publish does not need the build jobs": bool(builds) and all(b in needed for b in builds),
        "publish is not limited to refs/tags/py-v": "startsWith(github.ref, 'refs/tags/py-v')" in pub,
        "publish does not run on ubuntu-24.04": "runs-on: ubuntu-24.04" in pub,
        "publish environment is not pypi with the project url": "name: pypi" in pub
        and "url: https://pypi.org/p/pyrmathfluidfriction" in pub,
        "publish has no id-token: write": bool(re.search(r"^      id-token: write$", pub, re.M)),
        "publish does not download the wheels-* artifacts into dist": all(
            s in pub for s in ("pattern: wheels-*", "merge-multiple: true", "path: dist")
        ),
        "publish has no version check against the tag": "python/pyproject.toml" in pub
        and "${GITHUB_REF_NAME#py-v}" in pub,
        "publish has no file name check on dist": "pyrmathfluidfriction-*" in pub,
        "publish does not use pypa/gh-action-pypi-publish with packages-dir: dist": "pypa/gh-action-pypi-publish" in pub
        and "packages-dir: dist" in pub,
    }
    errors = [msg for msg, ok in checks.items() if not ok]
    errors += [name + " has id-token" for name, job in jobs.items() if name != "publish" and "id-token" in job]
    errors += ["unpinned: " + line.strip() for line in text.splitlines()
               if re.match(r"\s*-?\s*uses:", line) and not PIN.fullmatch(line)]
    return errors


text = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
errors = check(text)
if errors:
    sys.exit("gate: ERROR: wheels.yml: " + "; ".join(errors))
mutants = {
    "no publish job": text.replace("  publish:\n", "  notpublish:\n", 1),
    "unpinned action": text.replace("@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3", "@v1.14.3", 1),
    "v* tag trigger": text.replace('tags: ["py-v*"]', 'tags: ["py-v*", "v*"]', 1),
    "id-token in a build job": text.replace(
        "  wheels:\n",
        "  wheels:\n    permissions:\n      id-token: write\n",
        1,
    ),
    "publish without needs": text.replace("    needs: [wheels]", "    needs: []", 1),
}
for name, mutant in mutants.items():
    if mutant == text or not check(mutant):
        sys.exit("gate: ERROR: wheels.yml self-test: the check did not catch: " + name)
print("wheels.yml: publish job, trigger, pins and self-test OK")
PYWHEELS

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PYRELEASE'
import json
from pathlib import Path
import re
import sys


def require(condition, message):
    if not condition:
        sys.exit("gate: ERROR: release files: " + message)


citation = Path("CITATION.cff").read_text(encoding="utf-8")
zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))


def cff_scalar(key):
    values = re.findall(r"^" + re.escape(key) + r":[ \t]*(.*)$", citation, re.MULTILINE)
    require(len(values) == 1, "CITATION.cff needs one " + key)
    value = values[0].strip()
    return json.loads(value) if value.startswith('"') else value


require(cff_scalar("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
title = cff_scalar("title")
require(isinstance(title, str) and bool(title), "CITATION.cff title must not be empty")
require(cff_scalar("license") == "MIT OR Apache-2.0", "CITATION.cff license must be MIT OR Apache-2.0")
for key in ("orcid", "doi", "date-released"):
    values = re.findall(r"^[ \t]*(?:-[ \t]+)?" + key + r":[ \t]*(.*)$", citation, re.MULTILINE)
    require(all(value.strip() == '""' for value in values), "CITATION.cff " + key + " must be absent or empty")
require(isinstance(zenodo, dict), ".zenodo.json must be an object")
require(zenodo.get("title") == title, "release titles must match")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json license must be MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    require(zenodo.get(key) == "", ".zenodo.json " + key + " must be empty")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json needs creators")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", "each creator orcid must be empty")
PYRELEASE

step "crates.io package: file list and size"
python3 -I - <<'PYPACKAGE'
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile

ALLOWED = ("Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
           "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff")
PREFIXES = ("src/", "tests/", "examples/")
# Paths outside the default list that a test reads; Cargo.toml `include` and docs/RELEASE.md name them.
EXTRA = ("PLAN.md", "benches/batch.rs", "benches/plain_calls.rs", "capi/include/ricemath_fluid_friction.h", "capi/include/ricemath_fluid_friction_uncertain.h", "docs/uncertainty-scope.md", "docs/benchmarks.md", "docs/c-api.md", "docs/excel-xll.md",
         "docs/excel.md", "docs/go.md", "docs/guide/", "docs/matlab.md", "docs/metadata.toml",
         "docs/perl.md", "docs/python.md", "docs/validation/", "docs/validation-report.json",
         "docs/expansion/validation/",
         "docs/wasm.md", "spec/")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def fail(message):
    sys.exit("gate: ERROR: crates.io package: " + message)


def allowed(path):
    if path in ALLOWED or path.startswith(PREFIXES):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


result = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                        capture_output=True, text=True, check=False)
if result.returncode != 0:
    fail("cargo package --list failed (exit " + str(result.returncode) + "): " + result.stderr.strip())
files = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in files:
    if not allowed(path):
        fail("path not allowed in the package: " + path)
for path in REQUIRED:
    if path not in files:
        fail("required file missing from the package: " + path)
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in files:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.unlink(archive)
if size > LIMIT:
    fail("archive is " + str(size) + " bytes, larger than " + str(LIMIT))
print("crates.io package: " + str(len(files)) + " files, archive " + str(size) + " bytes")
PYPACKAGE

step "crates.io package: cargo test in the unpacked package, with no python3, node or git"
python3 -I - <<'PYPACKAGETEST'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile


def fail(message):
    sys.exit("gate: ERROR: package test: " + message)


repo = os.getcwd()
crate_glob = os.path.join(repo, "target", "package", "ricemath-fluid-friction-*.crate")
for old in glob.glob(crate_glob):
    os.unlink(old)
# Test binaries hold the unpack path (CARGO_MANIFEST_DIR); an older build would name a deleted folder.
shutil.rmtree(os.path.join(repo, "target", "package-test"), ignore_errors=True)
# ricemath-core 0.1.3 is not on the registry; the workspace patch is not part of the package.
patch = "patch.crates-io.ricemath-core.path='" + os.path.join(repo, "vendor", "generated", "num-core") + "'"
packed = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline", "--config", patch],
                        capture_output=True, text=True, check=False)
if packed.returncode != 0:
    fail("cargo package failed: " + packed.stderr.strip())
crates = glob.glob(crate_glob)
if len(crates) != 1:
    fail("expected exactly one .crate file, found " + str(len(crates)))
work = tempfile.mkdtemp(prefix="ff-package-test-")
try:
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(work, filter="data")
    folders = glob.glob(os.path.join(work, "ricemath-fluid-friction-*"))
    if len(folders) != 1:
        fail("expected one unpacked folder")
    bin_dir = os.path.join(work, "bin")
    os.mkdir(bin_dir)
    for name in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(name)
        if found is None:
            fail("tool not found: " + name)
        os.symlink(found, os.path.join(bin_dir, name))
    for name in ("python3", "node", "git"):
        stub = os.path.join(bin_dir, name)
        with open(stub, "w", encoding="utf-8") as handle:
            handle.write("#!/bin/sh\necho 'package test: " + name + " is not available' >&2\nexit 127\n")
        os.chmod(stub, 0o755)
    env = dict(os.environ)
    env["PATH"] = bin_dir
    env["CARGO_TARGET_DIR"] = os.path.join(repo, "target", "package-test")
    result = subprocess.run([os.path.join(bin_dir, "cargo"), "test", "--offline", "--no-fail-fast", "--config", patch],
                            cwd=folders[0], env=env, capture_output=True, text=True, check=False)
    if result.returncode != 0:
        sys.stdout.write(result.stdout)
        sys.stderr.write(result.stderr)
        fail("cargo test failed in the unpacked package (exit " + str(result.returncode) + ")")
    counts = [int(n) for n in re.findall(r"^test result: ok\. (\d+) passed", result.stdout, re.M)]
    if sum(counts) == 0:
        fail("no test ran in the unpacked package")
    print("package test: " + str(sum(counts)) + " tests passed in " + str(len(counts)) + " test binaries")
finally:
    shutil.rmtree(work, ignore_errors=True)
PYPACKAGETEST

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function has a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "bibliography register: sources and methods (standard-library check)"
python3 -I tools/bibliography.py --check

step "user pages: plain words, footer and banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "install lines name no version number (standard-library check)"
python3 -I tools/check_install_lines.py --self-test
python3 -I tools/check_install_lines.py

step "NOTICE: licence texts of the crates in compiled packages are current (standard-library check)"
python3 -I tools/third_party_notices.py --check || fail "NOTICE is old"

step "NOTICE: the npm package and the C archive copy the same NOTICE (standard-library check)"
python3 -I - <<'PYNOTICECOPY'
from pathlib import Path
checks = {
    "wasm/build-npm.sh": "cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/",
    ".github/workflows/c-release.yml": 'cp LICENSE-MIT LICENSE-APACHE NOTICE "$package/"',
}
for name, line in checks.items():
    if line not in Path(name).read_text(encoding="utf-8"):
        raise SystemExit("gate: ERROR: " + name + " does not copy NOTICE with the licence files")
if '"NOTICE"' not in Path("wasm/js/package.json").read_text(encoding="utf-8"):
    raise SystemExit("gate: ERROR: wasm/js/package.json does not ship NOTICE")
print("npm and C archive copy NOTICE with the licence files")
PYNOTICECOPY

step "cargo fmt --check"
cargo fmt --all --check

export CLIPPY_CONF_DIR="$(pwd)/tools/lint"
step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "public functions keep their rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py
python3 -I tools/lint/check_fn_docs.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort)
if [ -z "$C_FILES" ]; then
  echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort); do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then "$TSC" -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf


step "SIMD feature: clippy and tests with --features simd"
cargo clippy --offline --locked $J -p ricemath-fluid-friction --all-targets --features simd -- -D warnings
cargo test --offline --locked $J -p ricemath-fluid-friction --features simd
cargo build --offline --locked $J -p ricemath-fluid-friction --no-default-features --features simd

step "SIMD: batch tests with the scalar kernel forced"
RICEMATH_FLUID_FRICTION_BATCH_KERNEL=scalar cargo test --offline --locked $J -p ricemath-fluid-friction --features simd --test batch --test batch_kernels

step "SIMD: aarch64 NEON kernels pass clippy and build without std (aarch64-unknown-linux-gnu)"
cargo clippy --offline --locked $J -p ricemath-fluid-friction --features simd --target aarch64-unknown-linux-gnu --all-targets -- -D warnings
cargo build --offline --locked $J -p ricemath-fluid-friction --features simd --lib --no-default-features --target aarch64-unknown-linux-gnu

step "SIMD: aarch64 batch tests under qemu-user"
QEMU=qemu-aarch64
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU -L /usr/aarch64-linux-gnu" cargo test --offline --locked $J -p ricemath-fluid-friction --features simd --target aarch64-unknown-linux-gnu --test batch --test batch_kernels

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-fluid-friction-capi
mkdir -p target/capi

step "C library: header equals exports"
python3 -I tools/test_check_c_exports.py
python3 -I tools/check_c_exports.py target/release/libricemath_fluid_friction_capi.a capi/include/ricemath_fluid_friction.h capi/include/ricemath_fluid_friction_uncertain.h

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_fluid_friction_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: header is valid C++11"
printf '#include "ricemath_fluid_friction.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -

step "C library: C test of every exported function"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/functions.c target/release/libricemath_fluid_friction_capi.a -ldl -lpthread -lm -o target/capi/functions
target/capi/functions

step "C library: optional uncertainty header, C99 test and C++11 header order"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/uncertain.c target/release/libricemath_fluid_friction_capi.a -ldl -lpthread -lm -o target/capi/uncertain
target/capi/uncertain
c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include capi/tests/uncertain_headers.cpp

step "C library: measured calls (_u, _f32_u), generated files current, C99 harness"
python3 tools/capi/gen_measured.py --check
python3 tools/capi/gen_java_uncertain.py --check
python3 -I tools/test_check_scope_forms.py
python3 -I tools/check_scope_forms.py
python3 -I tools/test_check_go_uncertain_coverage.py
python3 -I tools/check_go_uncertain_coverage.py
python3 -I tools/test_check_ada_uncertain_coverage.py
python3 -I tools/check_ada_uncertain_coverage.py
python3 -I tools/check_xll_uncertain.py
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -I capi/tests capi/tests/measured.c target/release/libricemath_fluid_friction_capi.a -ldl -lpthread -lm -o target/capi/measured
target/capi/measured tests/data/uncertain_reference.tsv
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/measured.c target/release/libricemath_fluid_friction_capi.a -ldl -lpthread -lm -o target/capi/measured-example
target/capi/measured-example

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_fluid_friction_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_fluid_friction_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual
sh capi/tests/page_examples.sh target/release/libricemath_fluid_friction_capi.a target/capi

step "WebAssembly: module builds; wrapper smoke test and types check under Node"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-fluid-friction-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_fluid_friction_wasm.wasm target/wasm/ricemath_fluid_friction_wasm.wasm
node tools/wasm-replay/check-types.mjs target/wasm/ricemath_fluid_friction_wasm.wasm
node tools/wasm-replay/smoke.mjs target/wasm/ricemath_fluid_friction_wasm.wasm

step "WebAssembly: fixture replay under Node, same bits as the Rust core (f64 and f32)"
cargo run --offline --locked $J --quiet -p ricemath-fluid-friction-wasm --example fixture_results > target/wasm/fixture_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-fluid-friction-wasm --example fixture_results -- --ducts > target/wasm/fixture_results_ducts.tsv
node tools/wasm-replay/replay.mjs target/wasm/ricemath_fluid_friction_wasm.wasm < target/wasm/fixture_results_ducts.tsv

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_fluid_friction_wasm.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "WebAssembly: README of the npm package, example and links"
RICEMATH_FF_WASM="$PWD/target/wasm/ricemath_fluid_friction_wasm.wasm" node --test wasm/tests/readme.mjs

step "WebAssembly: measured inputs (value, stdDev, gradient) against the reference table"
RICEMATH_FF_WASM="$PWD/target/wasm/ricemath_fluid_friction_wasm.wasm" node --test wasm/tests/measured.mjs

EXCEL_START=$SECONDS
excel_time() { echo "Excel step seconds: $((SECONDS - EXCEL_START))"; EXCEL_START=$SECONDS; }

step "Excel: functions.json matches the JSDoc of excel/src/functions.ts"
if [ ! -f excel/tools/gen-functions-json.mjs ]; then
  echo "SKIPPED: generator not added yet"
else
  node excel/tools/gen-functions-json.mjs --check
fi
excel_time

step "Excel: tsc --strict --noEmit (src and tests)"
"$TSC" -p excel/tsconfig.json --noEmit
EXCEL_FLAGS_TEXT=$(python3 -I -c '
import json
with open("excel/tsconfig.json") as source:
    options = json.load(source)["compilerOptions"]
for key, value in options.items():
    if key != "types":
        print("--" + key)
        print(",".join(value) if isinstance(value, list) else str(value).lower())
')
mapfile -t EXCEL_FLAGS <<<"$EXCEL_FLAGS_TEXT"
"$TSC" "${EXCEL_FLAGS[@]}" --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.ts
excel_time

step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'PYLINT'
from pathlib import Path
import re
import sys
valid = re.compile(r"// eslint-disable-next-line [@\w/.-]+(?:,\s*[@\w/.-]+)* -- \S.*")
failed = False
for root in ("excel",):
    for path in sorted(Path(root).rglob("*")):
        if path.suffix not in (".ts", ".js", ".mjs"):
            continue
        for line, text in enumerate(path.read_text().splitlines(), 1):
            if re.search(r"\beslint-disable\b", text):
                if not valid.fullmatch(text.strip()):
                    print(f"{path}:{line}: eslint-disable requires a rule and -- <reason>")
                    failed = True
sys.exit(1 if failed else 0)
PYLINT
RICEMATH_JS_TOOLS="$JS_TOOLS" "$ESLINT" --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
EXCEL_FORMAT=(excel/src excel/tests)
if [ -d excel/tools ]; then EXCEL_FORMAT+=(excel/tools); fi
"$PRETTIER" --config excel/package.json --check "${EXCEL_FORMAT[@]}"
excel_time

step "Excel: manifest checks"
if [ ! -f excel/manifest.xml ]; then
  echo "SKIPPED: manifest not added yet"
else
  node excel/tools/check-manifest.mjs excel/manifest.xml
fi
excel_time

step "Excel: custom functions under Node over the wasm module"
RICEMATH_FF_WASM="$PWD/target/wasm/ricemath_fluid_friction_wasm.wasm" \
  RICEMATH_FF_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
  node --experimental-strip-types --test excel/tests/*.test.ts
excel_time

step "Excel: add-in build into target/excel/dist"
if [ ! -f excel/tools/build-addin.mjs ]; then
  echo "SKIPPED: add-in builder not added yet"
else
  node excel/tools/build-addin.mjs target/excel/dist
fi
excel_time

XLL_START=$SECONDS
xll_time() { echo "XLL step seconds: $((SECONDS - XLL_START))"; XLL_START=$SECONDS; }
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_LIB="target/$XLL_TARGET/release/libricemath_fluid_friction_capi.a"
XLL_OUT=target/xll
XLL_FLAGS="-std=c11 -O2 -static-libgcc -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"

step "XLL: capi static library for x86_64-pc-windows-gnu"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-friction-capi
xll_time

step "XLL: cross build with -Wall -Wextra -Werror"
mkdir -p "$XLL_OUT"
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-friction-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -n 1)
[ -n "$NATIVE" ] || NATIVE="-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt"
# shellcheck disable=SC2086
"$XLL_CC" $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o "$XLL_OUT/ricemath_fluid_friction.xll"
# shellcheck disable=SC2086
"$XLL_CC" $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o "$XLL_OUT/harness.exe"
xll_time

step "XLL: clang-tidy and cppcheck"
XLL_SRC="excel-xll/src/xll.c excel-xll/tests/harness.c"
MINGW_INC=$("$XLL_CC" -print-file-name=include)/../../../../x86_64-w64-mingw32/include
[ -d "$MINGW_INC" ] || MINGW_INC=/usr/x86_64-w64-mingw32/include
# shellcheck disable=SC2086
clang-tidy --config-file=excel-xll/.clang-tidy --quiet $XLL_SRC -- --target=x86_64-w64-mingw32 -isystem "$MINGW_INC" -std=c11 -Icapi/include -Iexcel-xll/src
# shellcheck disable=SC2086
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src $XLL_SRC
xll_time

step "XLL: UDF harness under wine"
# LoadLibraryW needs a Windows path; Wine maps the Unix root to drive Z:.
XLL_DLL="Z:${PWD//\//\\}\\target\\xll\\ricemath_fluid_friction.xll"
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe "$XLL_DLL" target/wasm/fixture_results.tsv tests/fixtures
xll_time

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
for fixture in go/testdata/fixtures/*; do
  reference="tests/fixtures/${fixture##*/}"
  cmp -s "$fixture" "$reference" || fail "$fixture differs from $reference"
done
(cd go; go build ./...; go vet -tags ricemath_capi ./...)

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go) || exit 1
  if [ -n "$out" ]; then
    printf '%s\n' "$out"
    exit 1
  fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi --allow-parallel-runners ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go; CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./...; CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  os="${pair%/*}"
  arch="${pair#*/}"
  (cd go && CGO_ENABLED=0 GOOS="$os" GOARCH="$arch" go build ./...)
  if [ "$arch" = "s390x" ]; then
    (cd go && CGO_ENABLED=0 GOOS="$os" GOARCH="$arch" go vet ./...)
  fi
done

step "Go: the module alone (a copy of go/ outside the repository)"
(
  tmp=$(mktemp -d)
  trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$tmp"' EXIT
  git archive --format=tar --output="$tmp/go.tar" HEAD go
  tar -xf "$tmp/go.tar" -C "$tmp"
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/fluid-friction
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)

step "Ada: optional tool regression tests"
bash ada/gate.sh --self-test
bash ada/gate.sh

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml --select ALL python
ruff format --config tools/lint/ruff.toml --check python
step "Python: public names of pyrmathfluidfriction have complete types (pyright --verifytypes, 100 percent)"
command -v pyright >/dev/null 2>&1 || fail "required tool pyright is not installed (pip install pyright); this step is not skipped"
PYRIGHT_OUT=$(PYTHONPATH=python pyright --verifytypes pyrmathfluidfriction --ignoreexternal 2>&1) || { printf '%s\n' "$PYRIGHT_OUT"; fail "pyright --verifytypes reports errors"; }
printf '%s\n' "$PYRIGHT_OUT" | tail -3
printf '%s\n' "$PYRIGHT_OUT" | grep -q 'Type completeness score: 100%' || { printf '%s\n' "$PYRIGHT_OUT"; fail "pyright --verifytypes completeness is below 100 percent"; }
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-fluid-friction-wasm --example fixture_results -- --ducts > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_FRICTION_LIB="$PWD/target/release/libricemath_fluid_friction_capi.so" RICEMATH_FLUID_FRICTION_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests tests/test_bdd_fluidfriction_python.py
step "R: package builds against the C library and its tests replay the cases (r/)"
cmp -s r/inst/include/ricemath_fluid_friction.h capi/include/ricemath_fluid_friction.h || fail "r/inst/include/ricemath_fluid_friction.h differs from capi/include/ricemath_fluid_friction.h"
R_VERSION_CRATE=$(python3 -I -c 'import tomllib,sys; print(tomllib.load(open(sys.argv[1],"rb"))["package"]["version"])' Cargo.toml)
grep -qx "Version: $R_VERSION_CRATE" r/DESCRIPTION || fail "r/DESCRIPTION version differs from Cargo.toml version $R_VERSION_CRATE"
bash r/tools/check.sh "$PWD/target/release" "$PWD/tests/fixtures" "$PWD/target/r"
step "Python: version equals the crate version"
CRATE_VERSION=$(python3 -I -c 'import tomllib,sys; print(tomllib.load(open(sys.argv[1],"rb"))["package"]["version"])' Cargo.toml)
PY_VERSION=$(python3 -I -c 'import tomllib,sys; print(tomllib.load(open(sys.argv[1],"rb"))["project"]["version"])' python/pyproject.toml)
[ "$CRATE_VERSION" = "$PY_VERSION" ] || fail "python/pyproject.toml version $PY_VERSION differs from Cargo.toml version $CRATE_VERSION"
step "Python: wheel build (maturin, pyo3 module), install and replay"
# A prerequisite like pytest: a missing maturin fails the gate, it does not skip this step.
command -v maturin >/dev/null 2>&1 || fail "maturin is required for the pyrmathfluidfriction wheel"
python3 -c 'import shutil; [shutil.rmtree(p, ignore_errors=True) for p in ("target/wheels", "target/wheel-venv", "target/wheel-run")]'
# The wheel carries the licence files: copies in python/ (kept out of git, see .gitignore).
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
(cd python && CARGO_TARGET_DIR="$OLDPWD/target/pyo3" maturin build --offline --locked --release -j 2 -i python3 -o "$OLDPWD/target/wheels")
WHEELS=$(find target/wheels -name 'pyrmathfluidfriction-*.whl' | sort)
[ "$(printf '%s\n' "$WHEELS" | grep -c .)" = 1 ] || fail "expected exactly one pyrmathfluidfriction wheel, found: $WHEELS"
python3 -I - "$WHEELS" <<'PYWHEELNOTICE'
import sys, zipfile
from pathlib import Path
wheel = zipfile.ZipFile(sys.argv[1])
dist = [n for n in wheel.namelist() if n.endswith(".dist-info/METADATA")][0].rsplit("/", 1)[0]
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    if wheel.read(f"{dist}/licenses/{name}") != Path(name).read_bytes():
        sys.exit("gate: ERROR: wheel licence file differs from the root file: " + name)
print("wheel: LICENSE-MIT, LICENSE-APACHE and NOTICE equal the root files")
PYWHEELNOTICE
case "$WHEELS" in
  target/wheels/pyrmathfluidfriction-$CRATE_VERSION-cp311-abi3-*.whl) ;;
  *) fail "unexpected wheel name: $WHEELS" ;;
esac
python3 -I -m zipfile -l "$WHEELS" | grep -Eq 'pyrmathfluidfriction/_native_pyo3\.[^ ]*(so|pyd) ' || fail "wheel has no pyrmathfluidfriction/_native_pyo3 module"
python3 -I -m zipfile -l "$WHEELS" | grep -q 'pyrmathfluidfriction/_native\.py ' || fail "wheel has no ctypes layer"
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "$WHEELS"
mkdir -p target/wheel-run
(
  cd target/wheel-run
  unset RICEMATH_FLUID_FRICTION_LIB PYTHONPATH
  VENV_PY="$OLDPWD/target/wheel-venv/bin/python"
  INSTALLED=$("$VENV_PY" -I -c 'import pyrmathfluidfriction as f; assert f._impl is f._native_pyo3, f._BACKEND; print(f._native_pyo3.__file__)')
  case "$INSTALLED" in
    "$OLDPWD/target/wheel-venv/"*) ;;
    *) fail "pyrmathfluidfriction._native_pyo3 imported from $INSTALLED, not the wheel venv" ;;
  esac
  # The replay runs through the pyo3 module: no C library is set, so the ctypes layer cannot load.
  PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_FRICTION_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
    "$VENV_PY" -m pytest -q -p no:cacheprovider --rootdir . "$OLDPWD/python/tests/test_replay.py"
  # The parity test loads the ctypes layer too, so it needs the self-built C library.
  PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_FRICTION_LIB="$OLDPWD/target/release/libricemath_fluid_friction_capi.so" \
    "$VENV_PY" -m pytest -q -p no:cacheprovider --rootdir . "$OLDPWD/python/tests/test_pyo3_parity.py"
)
step "Python: pyo3 package (python/pyo3): fmt, clippy, build, wheel, tests"
(
  export CARGO_TARGET_DIR="$PWD/target/pyo3"
  cargo fmt --manifest-path python/pyo3/Cargo.toml --check
  cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
  cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
  python3 -c 'import shutil; [shutil.rmtree(p, ignore_errors=True) for p in ("target/pyo3/wheels", "target/pyo3/site")]'
  maturin build --offline --locked --release -j 2 -m python/pyo3/Cargo.toml -i python3 -o target/pyo3/wheels
  python3 -I -m zipfile -e target/pyo3/wheels/*.whl target/pyo3/site
  PYTHONPATH="$PWD/target/pyo3/site:$PWD/python" PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_FRICTION_LIB="$PWD/target/release/libricemath_fluid_friction_capi.so" RICEMATH_FLUID_FRICTION_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests
)
step "Python: keep.rs lists every exported C function (tools/gen_keep.py --check)"
python3 -I tools/gen_keep.py --check
step "Python: free-threaded feature checks with the normal Python (python/pyo3)"
CARGO_TARGET_DIR="$PWD/target/pyo3" cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --no-default-features --features free-threaded
step "Python: source package holds the Rust sources and no built file; install it with no C library and replay"
python3 -c 'import shutil; shutil.rmtree("target/sdist-out", ignore_errors=True)'
# The sdist of the root crate already holds LICENSE-MIT, LICENSE-APACHE and NOTICE: the copies in python/ would clash.
python3 -I -c 'import os; [os.remove(p) for p in ("python/LICENSE-MIT", "python/LICENSE-APACHE", "python/NOTICE") if os.path.exists(p)]'
(cd python && maturin sdist --out ../target/sdist-out)
python3 -I - target/sdist-out <<'PYSDIST'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("pyrmathfluidfriction-*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"gate: ERROR: expected one source package, found {archives}")
with tarfile.open(archives[0]) as tar:
    names = [m.name.split("/", 1)[1] for m in tar.getmembers() if m.isfile() and "/" in m.name]
errors = []
for needed in ("src/lib.rs", "Cargo.toml", "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE",
               "capi/Cargo.toml", "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock",
               "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs"):
    if needed not in names:
        errors.append("missing " + needed)
for prefix in ("capi/src/", "python/pyo3/src/"):
    if not any(n.startswith(prefix) and n.endswith(".rs") for n in names):
        errors.append("no Rust source under " + prefix)
built = (".so", ".dylib", ".dll", ".a", ".lib", ".pyd")
errors += ["built file " + n for n in names if n.endswith(built) or ".so." in n]
if errors:
    sys.exit("gate: ERROR: source package: " + "; ".join(errors))
PYSDIST
bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv
PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort)
step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do
  perl -Iperl/lib -c "$f"
done
for f in $(find perl -type f -name '*.pm' | sort); do
  podchecker -warnings -warnings "$f"
done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
for f in $PERL_FILES; do
  perlcritic --profile perl/.perlcriticrc "$f"
done
BAD_CRITIC=$(grep -En '##[[:space:]]*no[[:space:]]+critic' $PERL_FILES | grep -Ev '##[[:space:]]*no[[:space:]]+critic[[:space:]]*\([A-Za-z]+::[A-Za-z:]+\)[[:space:]]+--[[:space:]]+[^[:space:]]' || true)
if [ -n "$BAD_CRITIC" ]; then
  echo "FAIL: ## no critic needs a named policy and a reason after ' -- ':"
  echo "$BAD_CRITIC"
  exit 1
fi
step "Perl: perltidy -st shows no change"
for f in $PERL_FILES; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done
step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-fluid-friction-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-fluid-friction-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_FLUID_FRICTION_LIB="$PWD/target/release/libricemath_fluid_friction_capi.so" RICEMATH_FLUID_FRICTION_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
step "Perl: standalone CPAN tarball test outside the repository"
PERL_REPO="$PWD"
PERL_SRC_TMP=$(mktemp -d)
PERL_OUT_TMP=$(mktemp -d)
cp -R perl/. "$PERL_SRC_TMP/"
(cd "$PERL_SRC_TMP" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$PERL_SRC_TMP/Math-RiceMath-FluidFriction-v0.1.2.tar.gz" -C "$PERL_OUT_TMP"
(cd "$PERL_OUT_TMP/Math-RiceMath-FluidFriction-v0.1.2" && perl Makefile.PL && RICEMATH_FLUID_FRICTION_LIB="$PERL_REPO/target/release/libricemath_fluid_friction_capi.so" make test)

for tool in mh_style mh_lint mh_metric mkoctfile octave; do require_tool "$tool"; done
MATLAB_START=$SECONDS
matlab_time() { echo "MATLAB step seconds: $((SECONDS - MATLAB_START))"; MATLAB_START=$SECONDS; }
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
matlab_time
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
python3 -I - <<'MATLAB_LINT'
from pathlib import Path
import re
for path in Path("matlab").rglob("*.m"):
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if ("mh:ignore_style" in line and not re.search(r"mh:ignore_style\s+--\s+\S", line)
            or "pragma Justify" in line and not re.search(
                r'pragma Justify\(mh_metric,\s*"[^"]+",\s*"[^"\s][^"]*"\);', line)):
            raise SystemExit(f"{path}:{number}: lint exception requires a reason")
MATLAB_LINT
for tool in mh_style mh_lint mh_metric; do
  if "$tool" --help | grep -q -- --ci; then "$tool" --single --ci matlab/
  else "$tool" --single matlab/; fi
done
matlab_time
step "MATLAB: MEX gateway C lint"
MATLAB_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
MATLAB_WARN=(-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla)
gcc -std=c99 "${MATLAB_WARN[@]}" -fanalyzer "${MATLAB_INC[@]}" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${MATLAB_WARN[@]}" "${MATLAB_INC[@]}"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I"$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c
matlab_time
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-fluid-friction-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_friction_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidfriction_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-fluid-friction-wasm --example fixture_results -- --ducts > target/matlab/fixture_results.tsv
RICEMATH_FLUID_FRICTION_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
matlab_time
step "Fortran: fpm build and tests replay the cases (fortran/)"
python3 tools/fortran/gen_measured.py --check
cargo build --offline --locked $J --release -p ricemath-fluid-friction-capi
(
  cd fortran
  export LIBRARY_PATH="$OLDPWD/target/release${LIBRARY_PATH:+:$LIBRARY_PATH}"
  export LD_LIBRARY_PATH="$OLDPWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
  export RICEMATH_FIXTURES="$OLDPWD/tests/fixtures"
  fpm test --profile release --build-dir "$OLDPWD/target/fortran"
  fpm run --profile release --build-dir "$OLDPWD/target/fortran" --example pipe_example
)
step "COBOL: cobc (GnuCOBOL 3 or later) builds the tests, which replay the cases (cobol/)"
cobc_version=$(cobc --version | sed -n '1s/.*) \([0-9][0-9]*\)\..*/\1/p')
[ "${cobc_version:-0}" -ge 3 ] || fail "required cobc is GnuCOBOL 3 or later"
cargo build --offline --locked $J --release -p ricemath-fluid-friction-capi
mkdir -p target/cobol
python3 tools/cobol/gen_u.py --check || fail "cobol/copy/RMFFU.cpy differs from tools/cobol/gen_u.py"
for prog in test/replay test/duct test/uncertain example/pipe_example example/uncertain_example example/groups_example; do
  cobc -x -free -Wall -I cobol/copy -o "target/cobol/${prog##*/}" "cobol/$prog.cob" -L"$PWD/target/release" -lricemath_fluid_friction_capi 2>target/cobol/cobc.log || { cat target/cobol/cobc.log; fail "cobc failed on cobol/$prog.cob"; }
done
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" RICEMATH_FIXTURES="$PWD/tests/fixtures" target/cobol/replay
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" RICEMATH_FIXTURES="$PWD/tests/fixtures" target/cobol/duct
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" target/cobol/pipe_example
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" RICEMATH_FIXTURES="$PWD/tests/fixtures" target/cobol/uncertain
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" target/cobol/uncertain_example
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" target/cobol/groups_example | cmp - cobol/example/groups_example.out || fail "cobol/example/groups_example.out differs"
step "Java: javac -Xlint:all -Werror, tests, javadoc -Xdoclint:all (java/)"
require_tool javac
require_tool java
require_tool javadoc
require_tool jar
cargo build --offline --locked $J --release -p ricemath-fluid-friction-capi
mkdir -p target/java/classes target/java/doc
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/fluidfriction/*.java java/src/test/java/com/ricemath/fluidfriction/*.java java/src/test/java/example/*.java
javadoc -Xdoclint:all -Werror -quiet -d target/java/doc java/src/main/java/com/ricemath/fluidfriction/*.java
for t in CoverageTest DuctTest ReplayTest ErrorAndThreadTest ReadmeTest UncertainTypesTest PropagateTest ReferenceReplayTest; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.fluid-friction.lib="$PWD/target/release/libricemath_fluid_friction_capi.so" -cp target/java/classes "com.ricemath.fluidfriction.$t"
done
java --enable-native-access=ALL-UNNAMED -Dricemath.fluid-friction.lib="$PWD/target/release/libricemath_fluid_friction_capi.so" -cp target/java/classes example.Example >/dev/null
step "Java jar: build with the jar tool, run the replay from the jar with no library property, check pom.xml"
mkdir -p target/java/jar/native/linux-x86_64 target/java/jar-tests
cp target/release/libricemath_fluid_friction_capi.so target/java/jar/native/linux-x86_64/
jar_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
jar_file="target/java/ricemath-fluid-friction-$jar_version.jar"
jar --create --file "$jar_file" -C target/java/classes . -C target/java/jar native
javac --release 22 -Xlint:all -Werror -cp "$jar_file" -d target/java/jar-tests java/src/test/java/com/ricemath/fluidfriction/*.java
(
  unset RICEMATH_FLUID_FRICTION_LIB LD_LIBRARY_PATH
  for t in CoverageTest DuctTest ReplayTest ErrorAndThreadTest ReadmeTest LoaderTest; do
    java --enable-native-access=ALL-UNNAMED -cp "$jar_file:target/java/jar-tests" "com.ricemath.fluidfriction.$t"
  done
)
python3 -I - "$jar_version" <<'PY' || fail "java/pom.xml check failed"
import sys
import xml.etree.ElementTree as ET
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()
def get(path):
    node = root.find(path, ns)
    return (node.text or "").strip() if node is not None else ""
for path in ("m:groupId", "m:artifactId", "m:version", "m:name", "m:description", "m:url", "m:scm/m:url", "m:scm/m:connection", "m:scm/m:developerConnection", "m:developers/m:developer/m:name"):
    if not get(path):
        sys.exit("pom.xml lacks " + path)
if get("m:groupId") != "com.ricemath" or get("m:artifactId") != "ricemath-fluid-friction":
    sys.exit("pom.xml coordinates are wrong")
if get("m:version") != sys.argv[1]:
    sys.exit("pom.xml version differs from Cargo.toml")
names = [n.text for n in root.findall("m:licenses/m:license/m:name", ns)]
if names != ["MIT", "Apache-2.0"]:
    sys.exit("pom.xml licences are wrong")
if root.findall("m:dependencies", ns):
    sys.exit("pom.xml has a dependency")
plugins = {n.text for n in root.findall("m:build/m:plugins/m:plugin/m:artifactId", ns)}
if not {"maven-compiler-plugin", "maven-source-plugin", "maven-javadoc-plugin"} <= plugins:
    sys.exit("pom.xml lacks a compiler, source or javadoc plugin")
if get("m:properties/m:maven.compiler.release") != "22":
    sys.exit("pom.xml must target Java 22")
PY
step "C#: build and replay from the sources, pack the NuGet package, replay from the package with no library variable"
require_tool dotnet
cargo build --offline --locked $J --release -p ricemath-fluid-friction-capi
cs_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
case "$(uname -m)" in aarch64|arm64) cs_arch=arm64 ;; *) cs_arch=x64 ;; esac
cs_rid="linux-$cs_arch"
rm -rf target/csharp/stage target/nuget target/csharp/obj/Tests-pkg target/csharp/bin/Tests-pkg target/csharp/packages
mkdir -p "target/csharp/stage/runtimes/$cs_rid/native" target/nuget
cp target/release/libricemath_fluid_friction_capi.so "target/csharp/stage/runtimes/$cs_rid/native/"
RICEMATH_FLUID_FRICTION_LIB="$PWD/target/release/libricemath_fluid_friction_capi.so" dotnet run --project csharp/tests/Tests.csproj
dotnet pack csharp/src/RiceMath.FluidFriction.csproj -c Release -o target/nuget "-p:NativeStage=$PWD/target/csharp/stage"
python3 -I - "$cs_version" "$cs_rid" <<'PY' || fail "NuGet package check failed"
import glob
import sys
import xml.etree.ElementTree as ET
import zipfile
version, rid = sys.argv[1], sys.argv[2]
files = glob.glob("target/nuget/*.nupkg")
if files != ["target/nuget/RiceMath.FluidFriction." + version + ".nupkg"]:
    sys.exit("unexpected package files: " + repr(files))
z = zipfile.ZipFile(files[0])
names = z.namelist()
spec = [n for n in names if n.endswith(".nuspec")][0]
root = ET.fromstring(z.read(spec))
ns = {"n": root.tag.split("}")[0].strip("{")}
meta = root.find("n:metadata", ns)
def get(tag):
    node = meta.find("n:" + tag, ns)
    return (node.text or "").strip() if node is not None else ""
if get("id") != "RiceMath.FluidFriction" or get("version") != version:
    sys.exit("package id or version is wrong")
if get("license") != "MIT OR Apache-2.0" or get("readme") != "README.md":
    sys.exit("package licence or readme is wrong")
if get("projectUrl").rstrip("/") != "https://ricemath.com":
    sys.exit("package project url is wrong")
repo = meta.find("n:repository", ns)
if repo is None or not repo.get("url"):
    sys.exit("package lacks the repository field")
if meta.find("n:dependencies/n:group/n:dependency", ns) is not None:
    sys.exit("package has a dependency")
for need in ("README.md", "lib/net10.0/RiceMath.FluidFriction.dll", "lib/net10.0/RiceMath.FluidFriction.xml", "runtimes/" + rid + "/native/libricemath_fluid_friction_capi.so"):
    if need not in names:
        sys.exit("package lacks " + need)
PY
(
  unset RICEMATH_FLUID_FRICTION_LIB LD_LIBRARY_PATH
  dotnet restore csharp/tests/Tests.csproj --source "$PWD/target/nuget" --packages "$PWD/target/csharp/packages" -p:UsePackage=true "-p:PackageVersion=$cs_version" -p:PackageSuffix=-pkg
  dotnet run --no-restore --project csharp/tests/Tests.csproj -p:UsePackage=true "-p:PackageVersion=$cs_version" -p:PackageSuffix=-pkg
)
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi
printf '\nGATE GREEN\n'
