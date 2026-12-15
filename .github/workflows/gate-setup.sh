#!/usr/bin/env bash
# Install the tools and Rust targets tools/gate.sh requires.
# Downloads stay in this script. tools/gate.sh stays offline.
set -euo pipefail
cd "$(dirname "$0")/../.."
export DEBIAN_FRONTEND=noninteractive
# The package index of the runner image can be old. Refresh it, and try once more on a failure.
APT_PACKAGES="build-essential clang-tidy cppcheck gcc-aarch64-linux-gnu gcc-mingw-w64-x86-64 libc6-dev-arm64-cross libffi-platypus-perl libperl-critic-perl libtest2-suite-perl liboctave-dev octave perltidy python3-dev qemu-user wine wine64"
apt_install() {
  sudo apt-get update && sudo apt-get install -y --fix-missing $APT_PACKAGES
}
apt_install || { echo "apt-get failed; retry once"; sleep 5; apt_install; }
rustup component add rustfmt clippy
rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-package-lock --no-save typescript@5.9.3 eslint@9.39.5 prettier@3.10.1 typescript-eslint@8.74.0 @types/node@22.20.7
python3 -m pip install --user --break-system-packages ruff==0.17.6 maturin==1.16.0 pytest==9.2.0 miss_hit==0.9.44
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
