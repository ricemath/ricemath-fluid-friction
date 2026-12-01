//go:build cgo

package frictioncgo

// #include "ricemath_fluid_friction.h"
import "C"

import (
	"errors"
	"strings"

	ff "github.com/ricemath/ricemath-fluid-friction-rust/go"
)

func statusError(status C.int32_t, parameters string) error {
	switch C.rm_friction_status_kind(status) {
	case C.RM_FRICTION_OK:
		return nil
	case C.RM_FRICTION_INVALID_INPUT:
		names := strings.Split(parameters, ",")
		k := int(status)/256 - 1
		name := "unknown"
		if k >= 0 && k < len(names) {
			name = names[k]
		}
		reason := map[bool]string{true: "must be finite and at least 0", false: "must be finite and greater than 0"}[name == "ed" || name == "roughness" || name == "v"]
		return &ff.InvalidInputError{Name: name, Reason: reason}
	case C.RM_FRICTION_NO_VALUE:
		return &ff.NoValueError{Reason: "no value reported by the C library"}
	case C.RM_FRICTION_UNKNOWN_METHOD:
		return &ff.InvalidInputError{Name: "method", Reason: "unknown method"}
	}
	return errors.New("c library status: " + C.GoString(C.rm_friction_status_name(status)))
}
