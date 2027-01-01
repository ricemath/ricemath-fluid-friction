/* Number form ABI examples and error preservation. */
#include "ricemath_fluid_friction.h"
#include <assert.h>
#include <stddef.h>

int main(void) {
  double out = -1.0;
  float single = -1.0f;
  const rm_ratio re = {128, 1};
  const rm_ratio zero_den = {1, 0};
  const rm_ratio big = {INT64_C(9007199254740993), 1};
  assert(rm_friction_laminar_ratio(re, &out) == RM_FRICTION_OK);
  assert(out == 0.5);
  assert(rm_friction_laminar_i64(128, &out) == RM_FRICTION_OK);
  assert(out == 0.5);
  assert(rm_friction_laminar_f32(128.0f, &single) == RM_FRICTION_OK);
  assert(single == 0.5f);
  assert(rm_friction_laminar_ratio(big, &out) == 257);
  assert(out == 0.5);
  assert(rm_friction_laminar_ratio(zero_den, &out) == 257);
  assert(out == 0.5);
  assert(rm_friction_laminar_i64(INT64_C(9007199254740993), NULL) == RM_FRICTION_NULL_POINTER);
  return 0;
}
