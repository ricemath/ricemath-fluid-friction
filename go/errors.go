package fluidfriction

import "errors"

// ErrInvalidInput is the sentinel for an input that is not valid.
var ErrInvalidInput = errors.New("invalid input")

// ErrNoValue is the sentinel for a formula with no positive finite value.
var ErrNoValue = errors.New("no value")

// InvalidInputError is an input that is NaN, infinite, or outside its domain.
type InvalidInputError struct {
	// Name is the input name, for example "re" or "ed".
	Name string
	// Reason is what is wrong with the input.
	Reason string
}

// Error returns the Rust Display text "invalid input <name>: <reason>".
func (e *InvalidInputError) Error() string {
	return "invalid input " + e.Name + ": " + e.Reason
}

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool {
	return e != nil && target == ErrInvalidInput
}

// NoValueError is a valid input whose formula has no positive finite value.
type NoValueError struct {
	// Reason explains why there is no value.
	Reason string
}

// Error returns the Rust Display text "no value: <reason>".
func (e *NoValueError) Error() string {
	return "no value: " + e.Reason
}

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool {
	return e != nil && target == ErrNoValue
}
