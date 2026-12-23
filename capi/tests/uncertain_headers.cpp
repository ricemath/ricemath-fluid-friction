// Both headers in either order compile as C++ (guards of the shared types).
#include "ricemath_fluid_friction_uncertain.h"
#include "ricemath_fluid_friction.h"
static_assert(sizeof(rm_measured_out) == 24, "layout");
int main() { return 0; }
