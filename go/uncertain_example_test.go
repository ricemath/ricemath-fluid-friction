package fluidfriction_test

import (
	"fmt"

	ff "ricemath.com/fluid-friction"
)

func ExampleColebrookU_plain() {
	// docs:uncertain-plain
	fd, err := ff.Colebrook(1e5, 1e-4)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", fd)
	// docs:uncertain-end

	// Output:
	// 0.01851386608
}

func ExampleColebrookU() {
	// docs:uncertain-u
	re := ff.Measured{Value: 1e5, StdDev: 1e3}
	ed := ff.Measured{Value: 1e-4, StdDev: 1e-5}
	r, err := ff.ColebrookU(re, ed)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.4g\n", r.Value, r.StdDev)
	// docs:uncertain-end

	// Output:
	// 0.01851386608 6.138e-05
}
