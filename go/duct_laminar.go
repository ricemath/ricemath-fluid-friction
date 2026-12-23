package fluidfriction

import "math"

func checkRatio[T Float](name string, ratio T, closed bool) error {
	if err := checkNonNegative(name, ratio); err != nil {
		return err
	}
	if ratio > 1 || (!closed && ratio == 1) {
		return &InvalidInputError{Name: name, Reason: "must be at most 1 for a rectangle, and less than 1 for an annulus"}
	}
	return nil
}

// RectangularLaminarProduct returns the Darcy friction factor times Reynolds
// number for fully developed laminar flow in a rectangular duct.
// aspectRatio is height/width (dimensionless, height <= width), finite in [0, 1].
// Zero is the parallel-plate limit, 96. Reynolds number uses the hydraulic
// diameter from RectangularHydraulicDiameter.
// A nonfinite ratio or one outside [0, 1] gives InvalidInput.
func RectangularLaminarProduct[T Float](aspectRatio T) (T, error) {
	if err := checkRatio("aspect_ratio", aspectRatio, true); err != nil {
		return 0, err
	}
	a := float64(aspectRatio)
	if a == 0 {
		return 96, nil
	}
	sum, correction := 0.0, 0.0
	for j := range 128 {
		n := float64(2*j + 1)
		e := math.Exp(-n * math.Pi / a)
		term := (1 - e) / ((1 + e) * n * n * n * n * n)
		adjusted := term - correction
		next := sum + adjusted
		correction = (next - sum) - adjusted
		sum = next
	}
	x := 256.0
	tail := (1.0/8.0 - 5.0/(12.0*x*x)) / (x * x * x * x)
	pi5 := math.Pi * math.Pi * math.Pi * math.Pi * math.Pi
	bracket := 1 - 192*a*(sum+tail)/pi5
	return value(T(96 / ((1 + a) * (1 + a) * bracket)))
}

// AnnularLaminarProduct returns the Darcy friction factor times Reynolds
// number for fully developed laminar flow between concentric round walls.
// radiusRatio is inner/outer radius (dimensionless), finite in [0, 1).
// Zero is a round pipe, 64. Reynolds number uses AnnularHydraulicDiameter.
// A nonfinite ratio or one outside [0, 1) gives InvalidInput.
func AnnularLaminarProduct[T Float](radiusRatio T) (T, error) {
	if err := checkRatio("radius_ratio", radiusRatio, false); err != nil {
		return 0, err
	}
	k := float64(radiusRatio)
	if k == 0 {
		return 64, nil
	}
	q := (1 - k) / (1 + k)
	var product float64
	if q <= 0.5 {
		a, b, power := 0.0, 0.0, 1.0
		for j := range 40 {
			n := float64(2*j + 1)
			a += power / n
			b += power * (1/n + 1/(n+2))
			power *= q * q
		}
		product = 128 * a / b
	} else {
		product = 64 * (1 - k) * (1 - k) / (1 + k*k + (1-k*k)/math.Log(k))
	}
	return value(T(product))
}

// RectangularHydraulicDiameter returns 4 area/wetted perimeter of a
// rectangular duct. width and height use the same length unit, and the
// result uses it too. Both must be finite and positive; their order is free.
// A bad side gives InvalidInput; an unrepresentable result gives NoValue.
func RectangularHydraulicDiameter[T Float](width, height T) (T, error) {
	if err := checkPositive("width", width); err != nil {
		return 0, err
	}
	if err := checkPositive("height", height); err != nil {
		return 0, err
	}
	small, large := width, height
	if small > large {
		small, large = large, small
	}
	return value(small * (2 / (1 + small/large)))
}

// AnnularHydraulicDiameter returns 2 (outerRadius-innerRadius) for a
// concentric annulus. Radii use the same length unit, and so does the result.
// Inputs must be finite, outerRadius > 0 and 0 <= innerRadius < outerRadius.
// Radii outside this range give InvalidInput; an unrepresentable result gives NoValue.
func AnnularHydraulicDiameter[T Float](innerRadius, outerRadius T) (T, error) {
	if err := checkNonNegative("inner_radius", innerRadius); err != nil {
		return 0, err
	}
	if err := checkPositive("outer_radius", outerRadius); err != nil {
		return 0, err
	}
	if innerRadius >= outerRadius {
		return 0, &InvalidInputError{Name: "inner_radius", Reason: "must be less than outer_radius"}
	}
	return value(2 * (outerRadius - innerRadius))
}
