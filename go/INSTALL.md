# Install fluidfriction for Go

## Requirements

- Go 1.24 or newer. This is the `go` line of `go.mod`.
- No C compiler. The package is pure Go.

## Install

Run this command in your module:

```text
go get ricemath.com/fluid-friction@latest
```

To use a fixed version, run:

```text
go get ricemath.com/fluid-friction@v0.1.1
```

Import the package in your code:

```text
import "ricemath.com/fluid-friction"
```

## Check the install

Make this `main.go` and run `go run .`. It prints `0.01851386608`.

```go
package main

import (
	"fmt"

	ff "ricemath.com/fluid-friction"
)

func main() {
	fd, _ := ff.Colebrook(1e5, 1e-4)
	fmt.Printf("%.10g\n", fd)
}
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The `ricemath.com` go-import page names the `go/` folder of the repository. Go reads such a page from 1.25.

## Offline builds

Run `go mod vendor` while you have a network. Then build with `go build -mod=vendor`.

## Work from a clone

```text
git clone https://github.com/ricemath/ricemath-fluid-friction
cd ricemath-fluid-friction/go
go test ./...
```

Some tests read files of the repository outside `go/`. They run only in a clone.

## For maintainers

The folder `cgo/` holds the cgo package `frictioncgo`. It builds only with the tag `ricemath_capi` and needs the C library of this repository. The package does not work from the module cache.
