//go:build cgo

package frictioncgo

/*
#include "ricemath_fluid_friction.h"
*/
import "C"

import (
	"fmt"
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
		if k < 0 || k >= len(names) {
			return fmt.Errorf("C library status %d: %s", status, C.GoString(C.rm_friction_status_name(status)))
		}
		name, reason := names[k], "must be finite and greater than 0"
		if name == "ed" || name == "roughness" || name == "v" {
			reason = "must be finite and at least 0"
		}
		return &ff.InvalidInputError{Name: name, Reason: reason}
	case C.RM_FRICTION_NO_VALUE:
		return &ff.NoValueError{Reason: "no value reported by the C library"}
	case C.RM_FRICTION_UNKNOWN_METHOD:
		return &ff.InvalidInputError{Name: "method", Reason: "unknown method"}
	default:
		return fmt.Errorf("C library status %d: %s", status, C.GoString(C.rm_friction_status_name(status)))
	}
}
