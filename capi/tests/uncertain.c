/* C99 checks of the optional uncertainty header: layouts, a call, errors and notes. */
#include <math.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_fluid_friction_uncertain.h"

static int failures;
static const double X[2] = {1e5, 1e-4};
static const double SD[2] = {1e3, 1e-5};

static void check(int ok, int line) {
    if (!ok) {
        printf("FAIL line %d\n", line);
        failures++;
    }
}
#define CHECK(c) check((c) ? 1 : 0, __LINE__)

typedef struct {
    double value;
    double std_dev;
    int32_t note;
    double grad[2];
} Result;

static int32_t run(const double *x, const double *sd, const double *corr, Result *out) {
    return rm_friction_colebrook_propagate(x, sd, corr, &out->value, &out->std_dev, &out->note, out->grad, NULL);
}

static void test_layout(void) {
    CHECK(sizeof(rm_measured) == 16);
    CHECK(offsetof(rm_measured, std_dev) == 8);
    CHECK(sizeof(rm_measured_out) == 24);
    CHECK(offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured_f32) == 8);
    CHECK(offsetof(rm_measured_f32, std_dev) == 4);
    CHECK(sizeof(rm_measured_out_f32) == 12);
    CHECK(offsetof(rm_measured_out_f32, note) == 8);
}

static void test_values(void) {
    Result a = {-1, -1, -1, {-1, -1}};
    double plain = 0;
    CHECK(run(X, SD, NULL, &a) == 0);
    CHECK(rm_friction_colebrook(X[0], X[1], &plain) == 0);
    CHECK(plain == a.value);
    CHECK(a.std_dev > 0);
    CHECK(a.grad[0] < 0);
    CHECK(a.grad[1] > 0);
    CHECK(a.note == 0);

    /* full correlated sum */
    const double r[4] = {1, 0.5, 0.5, 1};
    Result b = {0, 0, 0, {0, 0}};
    CHECK(run(X, SD, r, &b) == 0);
    double var = a.grad[0] * a.grad[0] * SD[0] * SD[0] + a.grad[1] * a.grad[1] * SD[1] * SD[1]
        + a.grad[0] * a.grad[1] * SD[0] * SD[1];
    CHECK(fabs(b.std_dev * b.std_dev - var) <= 1e-9 * var);

    /* without the gradient the other results are unchanged */
    double v3 = 0;
    double s3 = 0;
    int32_t note = 0;
    CHECK(rm_friction_colebrook_propagate(X, SD, NULL, &v3, &s3, &note, NULL, NULL) == 0);
    CHECK(s3 == a.std_dev);

    /* all exact */
    const double z[2] = {0, 0};
    CHECK(run(X, z, NULL, &b) == 0);
    CHECK(b.std_dev == 0);
}

static void test_notes(void) {
    const double xe[2] = {1e5, 1e-5};
    const double se[2] = {1e3, 1e-5};
    Result a = {0, 0, 0, {0, 0}};
    CHECK(run(xe, se, NULL, &a) == 0);
    CHECK(a.note == RM_FRICTION_NOTE_NEAR_LIMIT + 256 * 2);
    CHECK(strcmp(rm_friction_note_text(a.note), "near_limit") == 0);
    CHECK(strcmp(rm_friction_note_text(0), "none") == 0);
}

static void test_errors(void) {
    Result a = {7, 8, 9, {-1, -1}};
    const char *detail = NULL;
    const double bad[2] = {-1, 1e-5};
    CHECK(rm_friction_colebrook_propagate(X, bad, NULL, &a.value, &a.std_dev, &a.note, NULL, &detail) == 7 + 256);
    CHECK(strcmp(detail, "std_dev") == 0);
    const double rb[4] = {1, 2, 2, 1};
    CHECK(run(X, SD, rb, &a) == RM_FRICTION_BAD_CORRELATION);
    CHECK(rm_friction_colebrook_propagate(NULL, SD, NULL, &a.value, &a.std_dev, &a.note, NULL, NULL) == RM_FRICTION_NULL_POINTER);
    const double lo[2] = {-5, 1e-4};
    const double z[2] = {0, 0};
    CHECK(run(lo, z, NULL, &a) == 257);
    CHECK(a.value == 7);
    CHECK(a.std_dev == 8);
    CHECK(a.note == 9);
    CHECK(rm_friction_friction_factor_with_propagate(99, X, SD, NULL, &a.value, &a.std_dev, &a.note, NULL, NULL) == RM_FRICTION_UNKNOWN_METHOD);
    CHECK(rm_friction_friction_factor_with_propagate(RM_FRICTION_METHOD_COLEBROOK, X, SD, NULL, &a.value, &a.std_dev, &a.note, NULL, NULL) == 0);
}

static void test_f32(void) {
    const float xf[2] = {1e5f, 1e-4f};
    const float sf[2] = {1e3f, 1e-5f};
    float vf = 0;
    float ssf = 0;
    int32_t note = 0;
    CHECK(rm_friction_colebrook_propagate_f32(xf, sf, NULL, &vf, &ssf, &note, NULL, NULL) == 0);
    CHECK(ssf > 0);
}

int main(void) {
    test_layout();
    test_values();
    test_notes();
    test_errors();
    test_f32();
    if (failures == 0) {
        printf("uncertain ok\n");
    }
    return failures != 0;
}
