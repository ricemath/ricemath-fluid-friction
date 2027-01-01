package fluidfriction

import "math"

// PipeResult holds the results of PipePressureDrop in SI units.
type PipeResult[T Float] struct {
	Velocity, Reynolds, RelativeRoughness                                  T
	FrictionFactor, PressureDrop, HeadLoss, PressureGradient, PumpingPower T
	// Laminar is true below LaminarTransitionPipe.
	Laminar bool
}

// PipePressureDrop computes a straight round pipe from volume flow (m³/s), density
// (kg/m³), dynamic viscosity (Pa s), diameter, roughness, length (m), and gravity
// (m/s²). All inputs must be finite and positive, except roughness may be zero
// and must be less than diameter. Errors name the first invalid input; derived
// results without a positive finite value return ErrNoValue.
func PipePressureDrop[T Float](volumeFlow, density, viscosity, diameter, roughness, length, gravity T) (PipeResult[T], error) {
	var zero PipeResult[T]
	for _, a := range []struct {
		name  string
		value T
	}{
		{"volume_flow", volumeFlow}, {"density", density}, {"viscosity", viscosity}, {"diameter", diameter},
	} {
		if err := checkPositive(a.name, a.value); err != nil {
			return zero, err
		}
	}
	if err := checkNonNegative("roughness", roughness); err != nil {
		return zero, err
	}
	if roughness >= diameter {
		return zero, &InvalidInputError{Name: "roughness", Reason: "must be less than the diameter"}
	}
	if err := checkPositive("length", length); err != nil {
		return zero, err
	}
	if err := checkPositive("gravity", gravity); err != nil {
		return zero, err
	}
	pi := float64(math.Pi)
	velocity, err := value(volumeFlow / (T(pi) * diameter * diameter / 4))
	if err != nil {
		return zero, err
	}
	reynolds, err := value(density * velocity * diameter / viscosity)
	if err != nil {
		return zero, err
	}
	relative := roughness / diameter
	fd, err := FrictionFactor(reynolds, relative)
	if err != nil {
		return zero, err
	}
	dp, err := DarcyWeisbach(fd, length, diameter, density, velocity)
	if err != nil {
		return zero, err
	}
	head, err := value(dp / (density * gravity))
	if err != nil {
		return zero, err
	}
	gradient, err := value(dp / length)
	if err != nil {
		return zero, err
	}
	power, err := value(dp * volumeFlow)
	if err != nil {
		return zero, err
	}
	transition := float64(LaminarTransitionPipe)
	return PipeResult[T]{
		Velocity: velocity, Reynolds: reynolds, RelativeRoughness: relative,
		FrictionFactor: fd, PressureDrop: dp, HeadLoss: head, PressureGradient: gradient,
		PumpingPower: power, Laminar: reynolds < T(transition),
	}, nil
}
