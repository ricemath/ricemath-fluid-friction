# Contribute to fluidfriction for Go

## Where behaviour comes from

The Go code is a port. The behaviour comes from the Rust crate and from `spec/` in this repository. A change starts there. Then change the Go code to match.

## Test

- In `go/`, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for everything. The last line must be `GATE GREEN`.

## Format and lint

`tools/gate.sh` runs `gofumpt`, `goimports`, `staticcheck` and `golangci-lint`. The lint rules are in `.golangci.yml` in this folder. Run these tools before you send a change.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures` in the repository root. The gate checks this. Do not edit them by hand.

## Report a problem

Open an issue at https://github.com/ricemath/ricemath-fluid-friction/issues.
