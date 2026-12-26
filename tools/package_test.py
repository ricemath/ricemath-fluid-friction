"""Test the crate package as a user gets it (standard library only).

Packs ricemath-fluid-friction, unpacks the one .crate file in a new temporary folder outside the
repository, and runs `cargo test --offline` there with a PATH that has only the build tools and
stub python3, node and git programs that end with 127. Prints the sum of the passed tests and
fails when it is 0.
"""

import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

TOOLS = ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar")
STUBS = ("python3", "node", "git")


def fail(message):
    sys.exit("gate: ERROR: package test: " + message)


def main():
    repo = os.getcwd()
    for old in glob.glob(os.path.join(repo, "target", "package", "ricemath-fluid-friction-*.crate")):
        os.unlink(old)
    # Test binaries hold the unpack path (CARGO_MANIFEST_DIR); an older build would name a deleted folder.
    shutil.rmtree(os.path.join(repo, "target", "package-test"), ignore_errors=True)
    # ricemath-core 0.1.3 is not on the registry; the workspace patch is not part of the package.
    patch = "patch.crates-io.ricemath-core.path='" + os.path.join(repo, "vendor", "generated", "num-core") + "'"
    packed = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline", "--config", patch],
                            capture_output=True, text=True, check=False)
    if packed.returncode != 0:
        fail("cargo package failed: " + packed.stderr.strip())
    crates = glob.glob(os.path.join(repo, "target", "package", "ricemath-fluid-friction-*.crate"))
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
        for name in TOOLS:
            found = shutil.which(name)
            if found is None:
                fail("tool not found: " + name)
            os.symlink(found, os.path.join(bin_dir, name))
        for name in STUBS:
            path = os.path.join(bin_dir, name)
            with open(path, "w", encoding="utf-8") as stub:
                stub.write("#!/bin/sh\necho 'package test: " + name + " is not available' >&2\nexit 127\n")
            os.chmod(path, 0o755)
        env = dict(os.environ)
        env["PATH"] = bin_dir
        env["CARGO_TARGET_DIR"] = os.path.join(repo, "target", "package-test")
        # cargo and rustc are rustup links; they need the toolchain home of the caller.
        result = subprocess.run([os.path.join(bin_dir, "cargo"), "test", "--offline", "--no-fail-fast", "--config", patch],
                                cwd=folders[0], env=env, capture_output=True, text=True, check=False)
        if result.returncode != 0:
            sys.stdout.write(result.stdout)
            sys.stderr.write(result.stderr)
            fail("cargo test failed in the unpacked package (exit " + str(result.returncode) + ")")
        counts = [int(n) for n in re.findall(r"^test result: ok\. (\d+) passed", result.stdout, re.M)]
        total = sum(counts)
        if total == 0:
            fail("no test ran in the unpacked package")
        print("package test: " + str(total) + " tests passed in " + str(len(counts)) + " test binaries")
    finally:
        shutil.rmtree(work, ignore_errors=True)


main()
