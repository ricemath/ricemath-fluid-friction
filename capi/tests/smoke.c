#include "ricemath_fluid_friction.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

static int passed = 0;
static int failed = 0;

static void check(int ok, const char *name)
{
    if (ok) {
        ++passed;
    } else {
        fprintf(stderr, "c smoke: FAILED %s\n", name);
        failed = 1;
    }
}

int main(void)
{
    double fd = -7.0;
    double g = -7.0;
    double dp = -7.0;
    double x = -7.0;
    float f = -7.0f;
    int32_t status;
    check(rm_friction_colebrook(1e5, 1e-4, &fd) == RM_FRICTION_OK
          && fabs(fd - 0.018513866077471648) <= 1e-15, "(a) colebrook");
    check(rm_friction_laminar_f32(128.0f, &f) == RM_FRICTION_OK
          && f == 0.5f, "(b) laminar_f32");
    check(rm_friction_friction_factor_with(RM_FRICTION_METHOD_COLEBROOK,
          1e5, 1e-4, &g) == RM_FRICTION_OK && g == fd, "(c) dispatcher");
    check(rm_friction_one_phase_dp(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0, &dp)
          == RM_FRICTION_OK && fabs(dp - 63.43447321097363) <= 1e-9,
          "(d) one_phase_dp");
    status = rm_friction_colebrook(0.0, 1e-4, &x);
    check(status == 257 && rm_friction_status_kind(status) == RM_FRICTION_INVALID_INPUT
          && rm_friction_status_input(status) == 0
          && strcmp(rm_friction_status_name(status), "invalid_input") == 0
          && x == -7.0, "(e) invalid input preserves output");
    check(rm_friction_colebrook(1e5, 1e-4, NULL) == RM_FRICTION_NULL_POINTER,
          "(f) null output");
    check(rm_friction_method_count() == RM_FRICTION_METHOD_COUNT
          && strcmp(rm_friction_method_name(RM_FRICTION_METHOD_FANG_2011), "fang_2011") == 0
          && rm_friction_laminar_transition_pipe() == RM_FRICTION_LAMINAR_TRANSITION_PIPE
          && rm_friction_version()[0] != '\0', "(g) metadata");
    printf("c smoke: %d checks passed\n", passed);
    return failed;
}
