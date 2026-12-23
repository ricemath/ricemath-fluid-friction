/* C99 checks of the optional uncertainty header: layouts, a call, errors and notes. */
#include <math.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_fluid_friction_uncertain.h"
#include "ricemath_fluid_friction_uncertain.h" /* second include: guards */

static int failures;
#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); failures++; } } while (0)

int main(void) {
    CHECK(sizeof(rm_measured) == 16 && offsetof(rm_measured, std_dev) == 8);
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4);
    CHECK(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8);

    double x[2] = {1e5, 1e-4};
    double sd[2] = {1e3, 1e-5};
    double v = -1;
    double s = -1;
    double g[2] = {-1, -1};
    double plain = 0;
    int32_t note = -1;
    const char *detail = NULL;
    CHECK(rm_friction_colebrook_propagate(x, sd, NULL, &v, &s, &note, g, &detail) == 0);
    CHECK(rm_friction_colebrook(x[0], x[1], &plain) == 0 && plain == v);
    CHECK(s > 0 && g[0] < 0 && g[1] > 0 && note == 0);

    /* full correlated sum */
    double r[4] = {1, 0.5, 0.5, 1};
    double s2 = 0;
    double v2 = 0;
    double g2[2];
    CHECK(rm_friction_colebrook_propagate(x, sd, r, &v2, &s2, &note, g2, NULL) == 0);
    double var = g[0] * g[0] * sd[0] * sd[0] + g[1] * g[1] * sd[1] * sd[1]
        + 2 * 0.5 * g[0] * g[1] * sd[0] * sd[1];
    CHECK(fabs(s2 * s2 - var) <= 1e-9 * var);
    /* without the gradient the other results are unchanged */
    double s3 = 0;
    double v3 = 0;
    CHECK(rm_friction_colebrook_propagate(x, sd, NULL, &v3, &s3, &note, NULL, NULL) == 0 && s3 == s);

    /* all exact */
    double z[2] = {0, 0};
    CHECK(rm_friction_colebrook_propagate(x, z, NULL, &v3, &s3, &note, g2, NULL) == 0 && s3 == 0);

    /* near limit: ed within 2 sd of 0 */
    double xe[2] = {1e5, 1e-5};
    double se[2] = {1e3, 1e-5};
    CHECK(rm_friction_colebrook_propagate(xe, se, NULL, &v3, &s3, &note, NULL, NULL) == 0);
    CHECK(note == RM_FRICTION_NOTE_NEAR_LIMIT + 256 * 2);
    CHECK(strcmp(rm_friction_note_text(note), "near_limit") == 0);
    CHECK(strcmp(rm_friction_note_text(0), "none") == 0);

    /* errors keep the outputs */
    double bad[2] = {-1, 1e-5};
    v3 = 7; s3 = 8; note = 9;
    CHECK(rm_friction_colebrook_propagate(x, bad, NULL, &v3, &s3, &note, NULL, &detail) == 7 + 256);
    CHECK(strcmp(detail, "std_dev") == 0 && v3 == 7 && s3 == 8 && note == 9);
    double rb[4] = {1, 2, 2, 1};
    CHECK(rm_friction_colebrook_propagate(x, sd, rb, &v3, &s3, &note, NULL, &detail) == RM_FRICTION_BAD_CORRELATION);
    CHECK(rm_friction_colebrook_propagate(NULL, sd, NULL, &v3, &s3, &note, NULL, NULL) == RM_FRICTION_NULL_POINTER);
    double lo[2] = {-5, 1e-4};
    CHECK(rm_friction_colebrook_propagate(lo, z, NULL, &v3, &s3, &note, NULL, &detail) == 257);
    CHECK(v3 == 7 && s3 == 8 && note == 9);
    CHECK(rm_friction_friction_factor_with_propagate(99, x, sd, NULL, &v3, &s3, &note, NULL, NULL) == RM_FRICTION_UNKNOWN_METHOD);
    CHECK(rm_friction_friction_factor_with_propagate(RM_FRICTION_METHOD_COLEBROOK, x, sd, NULL, &v3, &s3, &note, NULL, NULL) == 0);

    float xf[2] = {1e5f, 1e-4f};
    float sf[2] = {1e3f, 1e-5f};
    float vf = 0;
    float ssf = 0;
    CHECK(rm_friction_colebrook_propagate_f32(xf, sf, NULL, &vf, &ssf, &note, NULL, NULL) == 0 && ssf > 0);

    if (failures == 0) {
        printf("uncertain ok\n");
    }
    return failures != 0;
}
