package fluidfriction

import "math"

// DarcyWeisbach returns pressure drop in Pa: fd*l/d*rho*v*v/2.
// Length l and diameter d use m, density rho uses kg/m³, and velocity v uses m/s.
// fd, l, d and rho must be finite and positive; v must be finite and nonnegative.
// A zero velocity or any result without a positive finite value gives ErrNoValue.
func DarcyWeisbach[T Float](fd, l, d, rho, v T) (T, error) {
	if err := checkPositive("fd", fd); err != nil {
		return 0, err
	}
	if err := checkPositive("l", l); err != nil {
		return 0, err
	}
	if err := checkPositive("d", d); err != nil {
		return 0, err
	}
	if err := checkPositive("rho", rho); err != nil {
		return 0, err
	}
	if err := checkNonNegative("v", v); err != nil {
		return 0, err
	}
	return value(fd * l / d * rho * v * v / 2)
}

// OnePhaseDp returns single-phase pipe pressure drop in Pa using FrictionFactor.
// SI units: m in kg/s, rho in kg/m³, mu in Pa s, and d, roughness and l in m.
// All inputs must be finite and positive, except roughness may be zero.
// Errors from the friction factor and pressure calculation are propagated.
func OnePhaseDp[T Float](m, rho, mu, d, roughness, l T) (T, error) {
	if err := checkPositive("m", m); err != nil {
		return 0, err
	}
	if err := checkPositive("rho", rho); err != nil {
		return 0, err
	}
	if err := checkPositive("mu", mu); err != nil {
		return 0, err
	}
	if err := checkPositive("d", d); err != nil {
		return 0, err
	}
	if err := checkNonNegative("roughness", roughness); err != nil {
		return 0, err
	}
	if err := checkPositive("l", l); err != nil {
		return 0, err
	}
	pi := float64(math.Pi)
	v := m / (T(pi) / 4 * d * d * rho)
	re := rho * v * d / mu
	fd, err := FrictionFactor(re, roughness/d)
	if err != nil {
		return 0, err
	}
	return DarcyWeisbach(fd, l, d, rho, v)
}
