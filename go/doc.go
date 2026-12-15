// Package fluidfriction calculates the Darcy friction factor of single-phase
// flow in a round pipe, and the pressure drop that follows from it.
//
// It is a port of the Rust crate of the repository
// https://github.com/ricemath/ricemath-fluid-friction. It is pure Go and uses
// the standard library only. It needs no cgo.
//
// # Functions
//
// There is one function for each method, for example [Colebrook], [Clamond]
// and [Haaland]. [FrictionFactor] chooses a method. [FrictionFactorWith] uses
// the [Method] that you name. [DarcyWeisbach] and [OnePhaseDp] give a
// pressure drop in Pa.
//
// # Types
//
// The functions are generic over [Float]. It is float32 or float64, or a type
// whose underlying type is one of them. Each value function returns (T, error).
//
// # Errors
//
// An error is an [*InvalidInputError] or a [*NoValueError]. Use errors.Is with
// [ErrInvalidInput] or [ErrNoValue] to find the kind. Use errors.As to read the
// fields.
//
// # Examples
//
// The examples in example_test.go show the first steps.
package fluidfriction
