package fluidfriction_test

import (
	"errors"
	"fmt"

	ff "github.com/ricemath/ricemath-fluid-friction-rust/go"
)

func ExampleColebrook() {
	re, ed := 1e5, 1e-4
	fd, err := ff.Colebrook(re, ed)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", fd)
	// Output:
	// 0.01851386608
}

func ExampleFrictionFactorWith() {
	// docs:start
	re, ed := 1e5, 1e-4
	for _, m := range []ff.Method{ff.MethodColebrook, ff.MethodClamond, ff.MethodHaaland} {
		fd, err := ff.FrictionFactorWith(m, re, ed)
		if err != nil {
			fmt.Println(err)
			return
		}
		fmt.Printf("%s %.10g\n", m.Name(), fd)
	}
	// docs:end

	// Output:
	// colebrook 0.01851386608
	// clamond 0.01851386608
	// haaland 0.01826505301
}

func ExampleOnePhaseDp() {
	m, rho, mu := 10.0, 1000.0, 1e-5
	d, roughness, l := 0.1, 0.0, 1.0
	dp, err := ff.OnePhaseDp(m, rho, mu, d, roughness, l)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g Pa\n", dp)
	// Output:
	// 63.43447321 Pa
}

func Example_errors() {
	// docs:start
	_, err := ff.Colebrook(-1.0, 1e-4)
	fmt.Printf("%t\n", errors.Is(err, ff.ErrInvalidInput))
	var invalid *ff.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("%s: %s\n", invalid.Name, invalid.Reason)
		fmt.Printf("%v\n", err)
	}
	// docs:end

	// Output:
	// true
	// re: must be finite and greater than 0
	// invalid input re: must be finite and greater than 0
}
