#include "ricemath_fluid_friction.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

static int passed;
static int failed;
static int functions;
static int seen[34];

static void check(int ok, const char *name, const char *what)
{
    if (ok) {
        ++passed;
    } else {
        fprintf(stderr, "c functions: FAILED %s: %s\n", name, what);
        failed = 1;
    }
}

struct two {
    const char *name;
    int32_t (*f64)(double, double, double *);
    int32_t (*f32)(float, float, float *);
    int32_t method;
};
struct one {
    const char *name;
    int32_t (*f64)(double, double *);
    int32_t (*f32)(float, float *);
    int32_t method;
};
#define ROW(name, method) { #name, rm_friction_##name, rm_friction_##name##_f32, RM_FRICTION_METHOD_##method }
static const struct two re_ed[] = {
    ROW(colebrook, COLEBROOK),
    ROW(clamond, CLAMOND),
    ROW(moody, MOODY),
    ROW(alshul_1952, ALSHUL_1952),
    ROW(wood_1966, WOOD_1966),
    ROW(churchill_1973, CHURCHILL_1973),
    ROW(eck_1973, ECK_1973),
    ROW(jain_1976, JAIN_1976),
    ROW(swamee_jain_1976, SWAMEE_JAIN_1976),
    ROW(churchill_1977, CHURCHILL_1977),
    ROW(chen_1979, CHEN_1979),
    ROW(round_1980, ROUND_1980),
    ROW(shacham_1980, SHACHAM_1980),
    ROW(barr_1981, BARR_1981),
    ROW(zigrang_sylvester_1, ZIGRANG_SYLVESTER_1),
    ROW(zigrang_sylvester_2, ZIGRANG_SYLVESTER_2),
    ROW(haaland, HAALAND),
    ROW(serghides_1, SERGHIDES_1),
    ROW(serghides_2, SERGHIDES_2),
    ROW(tsal_1989, TSAL_1989),
    ROW(manadilli_1997, MANADILLI_1997),
    ROW(romeo_2002, ROMEO_2002),
    ROW(sonnad_goudar_2006, SONNAD_GOUDAR_2006),
    ROW(rao_kumar_2007, RAO_KUMAR_2007),
    ROW(buzzelli_2008, BUZZELLI_2008),
    ROW(avci_karagoz_2009, AVCI_KARAGOZ_2009),
    ROW(papaevangelo_2010, PAPAEVANGELO_2010),
    ROW(brkic_2011_1, BRKIC_2011_1),
    ROW(brkic_2011_2, BRKIC_2011_2),
    ROW(fang_2011, FANG_2011),
};
static const struct one re_only[] = {
    ROW(laminar, LAMINAR),
    ROW(blasius, BLASIUS),
    ROW(prandtl_von_karman_nikuradse, PRANDTL_VON_KARMAN_NIKURADSE),
};
static const struct one ed_only[] = {
    ROW(von_karman, VON_KARMAN),
};
#undef ROW

static void method_check(const char *name, int32_t method)
{
    check(method >= 0 && method < 34, name, "method in 0..33");
    if (method >= 0 && method < 34) {
        ++seen[method];
    }
    check(strcmp(rm_friction_method_name(method), name) == 0, name, "method name");
}

static void methods(void)
{
    size_t i;
    size_t group;
    double y;
    double w;
    for (i = 0; i < sizeof re_ed / sizeof re_ed[0]; ++i) {
        const struct two *r = &re_ed[i];
        const char *name = r->name;
        y = -7;
        check(r->f64(1e5, 1e-4, &y) == 0 && y > 0 && y < 1,
              name, "double value");
        ++functions;
        w = -7;
        check(rm_friction_friction_factor_with(r->method, 1e5, 1e-4, &w) == 0
              && w == y, name, "double dispatcher equality");
        w = -7;
        check(rm_friction_friction_factor_with(r->method, 1000.0, 1e-4, &w) == 0
              && w == 0.064, name, "double laminar dispatch");
        y = -7;
        check(r->f64(0, 1e-4, &y) == 257 && y == -7,
              name, "double invalid re preserves output");
        y = -7;
        check(r->f64(1e5, -1, &y) == 513 && y == -7,
              name, "double invalid ed preserves output");
        check(r->f64(1e5, 1e-4, NULL) == RM_FRICTION_NULL_POINTER,
              name, "double null output");
        method_check(name, r->method);
    }
    for (group = 0; group < 2; ++group) {
        const struct one *rows = group ? ed_only : re_only;
        size_t count = group ? sizeof ed_only / sizeof ed_only[0] : sizeof re_only / sizeof re_only[0];
        for (i = 0; i < count; ++i) {
            const struct one *r = &rows[i];
            const char *name = r->name;
            double input = group ? 1e-4 : 1e5;
            y = -7;
            check(r->f64(input, &y) == 0 && y > 0 && y < 1, name, "double value");
            ++functions;
            w = -7;
            check(rm_friction_friction_factor_with(r->method, 1e5, 1e-4, &w) == 0
                  && w == y, name, "double dispatcher equality");
            w = -7;
            check(rm_friction_friction_factor_with(r->method, 1000.0, 1e-4, &w) == 0
                  && w == 0.064, name, "double laminar dispatch");
            y = -7;
            check(r->f64(-1, &y) == 257 && y == -7,
                  name, "double invalid input preserves output");
            check(r->f64(input, NULL) == RM_FRICTION_NULL_POINTER, name, "double null output");
            method_check(name, r->method);
        }
    }
}

static void other(void)
{
    double y = -7;
    double c = -7;
    int method;
    check(rm_friction_clamond(1e5, 1e-4, &c) == 0,
          "clamond", "reference succeeds");
    check(rm_friction_friction_factor(1e5, 1e-4, &y) == 0 && y == c,
          "friction_factor", "default equals clamond");
    ++functions;
    y = -7;
    check(rm_friction_friction_factor(1000.0, 1e-4, &y) == 0 && y == 0.064,
          "friction_factor", "laminar dispatch");
    for (method = -1; method <= 34; method += 35) {
        y = -7;
        check(rm_friction_friction_factor_with(method, 1e5, 1e-4, &y)
              == RM_FRICTION_UNKNOWN_METHOD && y == -7,
              "friction_factor_with", "unknown method preserves output");
    }
    ++functions;
    y = -7;
    check(rm_friction_friction_factor_with(RM_FRICTION_METHOD_COLEBROOK, 0, 1e-4, &y)
          == 513 && y == -7, "friction_factor_with", "re is parameter 1");
    check(rm_friction_darcy_weisbach(0.02, 10, 0.1, 1000, 2, &y) == 0
          && fabs(y - 4000.0) <= 1e-9, "darcy_weisbach", "pressure value");
    ++functions;
    check(rm_friction_one_phase_dp(10, 1000, 1e-5, 0.1, 0, 1, &y) == 0
          && fabs(y - 63.43447321097363) <= 1e-9, "one_phase_dp", "pressure value");
    ++functions;
    y = -7;
    check(rm_friction_one_phase_dp(10, 0, 1e-5, 0.1, 0, 1, &y) == 513 && y == -7,
          "one_phase_dp", "invalid density preserves output");
    y = -7;
    check(rm_friction_one_phase_dp(10, 1000, 1e-5, 0.1, -1, 1, &y) == 1281 && y == -7,
          "one_phase_dp", "invalid roughness preserves output");
    y = -7;
    check(rm_friction_darcy_weisbach(0.02, 10, 0.1, 1000, -1, &y) == 1281 && y == -7,
          "darcy_weisbach", "invalid velocity preserves output");
}

static void methods_f32(void)
{
    size_t i;
    size_t group;
    float y;
    float w;
    for (i = 0; i < sizeof re_ed / sizeof re_ed[0]; ++i) {
        const struct two *r = &re_ed[i];
        const char *name = r->name;
        y = -7;
        check(r->f32(1e5f, 1e-4f, &y) == 0 && y > 0 && y < 1,
              name, "float value");
        ++functions;
        w = -7;
        check(rm_friction_friction_factor_with_f32(r->method, 1e5f, 1e-4f, &w) == 0
              && w == y, name, "float dispatcher equality");
        w = -7;
        check(rm_friction_friction_factor_with_f32(r->method, 1000.0f, 1e-4f, &w) == 0
              && w == 0.064f, name, "float laminar dispatch");
        y = -7;
        check(r->f32(0, 1e-4f, &y) == 257 && y == -7,
              name, "float invalid re preserves output");
        y = -7;
        check(r->f32(1e5f, -1, &y) == 513 && y == -7,
              name, "float invalid ed preserves output");
        check(r->f32(1e5f, 1e-4f, NULL) == RM_FRICTION_NULL_POINTER,
              name, "float null output");
    }
    for (group = 0; group < 2; ++group) {
        const struct one *rows = group ? ed_only : re_only;
        size_t count = group ? sizeof ed_only / sizeof ed_only[0] : sizeof re_only / sizeof re_only[0];
        for (i = 0; i < count; ++i) {
            const struct one *r = &rows[i];
            const char *name = r->name;
            float input = group ? 1e-4f : 1e5f;
            y = -7;
            check(r->f32(input, &y) == 0 && y > 0 && y < 1, name, "float value");
            ++functions;
            w = -7;
            check(rm_friction_friction_factor_with_f32(r->method, 1e5f, 1e-4f, &w) == 0
                  && w == y, name, "float dispatcher equality");
            w = -7;
            check(rm_friction_friction_factor_with_f32(r->method, 1000.0f, 1e-4f, &w) == 0
                  && w == 0.064f, name, "float laminar dispatch");
            y = -7;
            check(r->f32(-1, &y) == 257 && y == -7,
                  name, "float invalid input preserves output");
            check(r->f32(input, NULL) == RM_FRICTION_NULL_POINTER, name, "float null output");
        }
    }
}

static void other_f32(void)
{
    float y = -7;
    float c = -7;
    int method;
    check(rm_friction_clamond_f32(1e5f, 1e-4f, &c) == 0,
          "clamond_f32", "reference succeeds");
    check(rm_friction_friction_factor_f32(1e5f, 1e-4f, &y) == 0 && y == c,
          "friction_factor_f32", "default equals clamond");
    ++functions;
    y = -7;
    check(rm_friction_friction_factor_f32(1000.0f, 1e-4f, &y) == 0 && y == 0.064f,
          "friction_factor_f32", "laminar dispatch");
    for (method = -1; method <= 34; method += 35) {
        y = -7;
        check(rm_friction_friction_factor_with_f32(method, 1e5f, 1e-4f, &y)
              == RM_FRICTION_UNKNOWN_METHOD && y == -7,
              "friction_factor_with_f32", "unknown method preserves output");
    }
    ++functions;
    y = -7;
    check(rm_friction_friction_factor_with_f32(RM_FRICTION_METHOD_COLEBROOK, 0, 1e-4f, &y)
          == 513 && y == -7, "friction_factor_with_f32", "re is parameter 1");
    check(rm_friction_darcy_weisbach_f32(0.02f, 10, 0.1f, 1000, 2, &y) == 0
          && fabs((double)y - 4000.0) <= 1e-2, "darcy_weisbach_f32", "pressure value");
    ++functions;
    check(rm_friction_one_phase_dp_f32(10, 1000, 1e-5f, 0.1f, 0, 1, &y) == 0
          && fabs((double)y - 63.43447321097363) <= 1e-3, "one_phase_dp_f32", "pressure value");
    ++functions;
    y = -7;
    check(rm_friction_one_phase_dp_f32(10, 0, 1e-5f, 0.1f, 0, 1, &y) == 513 && y == -7,
          "one_phase_dp_f32", "invalid density preserves output");
    y = -7;
    check(rm_friction_one_phase_dp_f32(10, 1000, 1e-5f, 0.1f, -1, 1, &y) == 1281 && y == -7,
          "one_phase_dp_f32", "invalid roughness preserves output");
    y = -7;
    check(rm_friction_darcy_weisbach_f32(0.02f, 10, 0.1f, 1000, -1, &y) == 1281 && y == -7,
          "darcy_weisbach_f32", "invalid velocity preserves output");
}

int main(void)
{
    int i;
    const char *status_names[] = {
        "ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error", "unknown_method"
    };
    methods();
    methods_f32();
    other();
    other_f32();
    for (i = 0; i < 34; ++i) {
        check(seen[i] == 1, "method tables", "each number in 0..33 appears once");
    }
    for (i = 0; i <= 6; ++i) {
        check(strcmp(rm_friction_status_name(i), status_names[i]) == 0, "status_name", status_names[i]);
    }
    ++functions;
    check(strcmp(rm_friction_status_name(99), "unknown") == 0, "status_name", "unknown code");
    check(strcmp(rm_friction_status_name(513), "invalid_input") == 0, "status_name", "encoded code");
    check(rm_friction_status_kind(513) == 1, "status_kind", "encoded invalid input");
    ++functions;
    check(rm_friction_status_input(513) == 1, "status_input", "parameter position");
    ++functions;
    check(rm_friction_status_input(2) == -1, "status_input", "no position");
    check(rm_friction_method_count() == 34, "method_count", "34 methods");
    ++functions;
    check(strcmp(rm_friction_method_name(34), "unknown") == 0, "method_name", "unknown method");
    ++functions;
    check(rm_friction_laminar_transition_pipe() == 2040.0, "laminar_transition_pipe", "transition value");
    ++functions;
    check(rm_friction_version()[0] != '\0', "version", "nonempty");
    ++functions;
    check(functions == 83, "export coverage", "83 distinct functions called");
    if (!failed) {
        printf("c functions: %d checks passed, %d functions called\n", passed, functions);
    }
    return failed;
}
