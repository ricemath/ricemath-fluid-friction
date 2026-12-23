/* C99 checks of the measured calls (_u and _f32_u): coverage, reference replay, notes, errors,
 * four threads. Usage: measured <path to tests/data/uncertain_reference.tsv> */
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_fluid_friction_uncertain.h"
#include "measured_table.inc"

static int failures;
static void check(int ok, int line, const char *what) {
    if (!ok) {
        printf("FAIL line %d: %s\n", line, what);
        failures++;
    }
}
#define CHECK(c, what) check((c) ? 1 : 0, __LINE__, what)
#define COUNT ((int)(sizeof(TABLE) / sizeof(TABLE[0])))

static int same_bits64(double a, double b) { return memcmp(&a, &b, sizeof a) == 0; }
static int same_bits32(float a, float b) { return memcmp(&a, &b, sizeof a) == 0; }

static void sd_of(const Entry *e, double rel, double *s) {
    int i;
    for (i = 0; i < e->n; i++) s[i] = e->x[i] * rel;
}

/* Every in-scope function exists in both precisions; the output matches the propagation call. */
static void test_coverage(void) {
    int k;
    for (k = 0; k < COUNT; k++) {
        const Entry *e = &TABLE[k];
        double s[6];
        rm_measured_out o = {-1, -1, -1};
        rm_measured_out_f32 of = {-1, -1, -1};
        const char *detail = NULL;
        sd_of(e, 1e-3, s);
        CHECK(e->m64(e->x, s, &o, &detail) == 0, e->name);
        CHECK(e->m32(e->x, s, &of, &detail) == 0, e->name);
        CHECK(o.std_dev > 0 && of.std_dev > 0, e->name);
        if (e->p64) {
            double v = -1, d = -1;
            float vf = -1, df = -1;
            int32_t n = -1, nf = -1;
            CHECK(e->p64(e->x, s, &v, &d, &n) == 0, e->name);
            CHECK(same_bits64(v, o.value) && same_bits64(d, o.std_dev) && n == o.note, e->name);
            CHECK(e->p32(e->x, s, &vf, &df, &nf) == 0, e->name);
            CHECK(same_bits32(vf, of.value) && same_bits32(df, of.std_dev) && nf == of.note, e->name);
        }
        sd_of(e, 0.0, s);
        CHECK(e->m64(e->x, s, &o, NULL) == 0 && o.std_dev == 0, "exact f64");
        CHECK(e->m32(e->x, s, &of, NULL) == 0 && of.std_dev == 0, "exact f32");
    }
}

/* Replay of the reference table through the measured and the propagation calls. */
typedef struct {
    const char *name;
    int32_t (*plain)(double, double, double *);
    int32_t (*meas)(rm_measured, rm_measured, rm_measured_out *, const char **);
    int32_t (*meas32)(rm_measured_f32, rm_measured_f32, rm_measured_out_f32 *, const char **);
    int32_t (*prop)(const double *, const double *, const double *, double *, double *, int32_t *, double *, const char **);
} Ref;

static int close_to(double a, double b, double rel) { return fabs(a - b) <= rel * fabs(b) + 1e-300; }

static void test_replay(const char *path) {
    static const Ref REFS[] = {
        {"colebrook", rm_friction_colebrook, rm_friction_colebrook_u, rm_friction_colebrook_f32_u, rm_friction_colebrook_propagate},
        {"moody", rm_friction_moody, rm_friction_moody_u, rm_friction_moody_f32_u, rm_friction_moody_propagate},
        {"alshul_1952", rm_friction_alshul_1952, rm_friction_alshul_1952_u, rm_friction_alshul_1952_f32_u, rm_friction_alshul_1952_propagate},
        {"friction_factor", rm_friction_friction_factor, rm_friction_friction_factor_u, rm_friction_friction_factor_f32_u, rm_friction_friction_factor_propagate},
        {"clamond", rm_friction_clamond, rm_friction_clamond_u, rm_friction_clamond_f32_u, rm_friction_clamond_propagate},
    };
    char line[1024];
    int rows = 0;
    FILE *f = fopen(path, "r");
    if (!f) {
        CHECK(0, "reference table opens");
        return;
    }
    while (fgets(line, sizeof line, f)) {
        char name[64];
        double x1, x2, value, g1, g2;
        int r;
        if (line[0] == '#' || sscanf(line, "%63s %lf %lf %lf %lf %lf", name, &x1, &x2, &value, &g1, &g2) != 6) continue;
        for (r = 0; r < (int)(sizeof REFS / sizeof REFS[0]); r++) {
            const Ref *c = &REFS[r];
            rm_measured_out o = {0, 0, 0};
            rm_measured_out_f32 of = {0, 0, 0};
            double plain = 0, v = 0, d = 0, g[2] = {0, 0};
            double x[2], s[2];
            double sd1, sd2, expect;
            int32_t n = 0;
            if (strcmp(name, c->name) != 0) continue;
            sd1 = x1 * 1e-3;
            sd2 = x2 * 1e-3;
            x[0] = x1; x[1] = x2; s[0] = sd1; s[1] = sd2;
            expect = sqrt(g1 * g1 * sd1 * sd1 + g2 * g2 * sd2 * sd2);
            CHECK(c->plain(x1, x2, &plain) == 0, name);
            CHECK(close_to(plain, value, 1e-9), "nominal equals reference");
            CHECK(c->meas((rm_measured){x1, sd1}, (rm_measured){x2, sd2}, &o, NULL) == 0, name);
            CHECK(same_bits64(o.value, plain), "measured nominal bits equal plain");
            CHECK(close_to(o.std_dev, expect, 1e-7), "measured std_dev agrees with reference");
            CHECK(c->prop(x, s, NULL, &v, &d, &n, g, NULL) == 0, name);
            CHECK(same_bits64(v, o.value) && same_bits64(d, o.std_dev), "propagation equals measured");
            CHECK(close_to(g[0], g1, 1e-7) && close_to(g[1], g2, 1e-7), "propagation gradient agrees");
            CHECK(c->meas32((rm_measured_f32){(float)x1, (float)sd1}, (rm_measured_f32){(float)x2, (float)sd2}, &of, NULL) == 0, name);
            CHECK(close_to(of.value, value, 2e-4), "f32 nominal near reference");
            CHECK(close_to(of.std_dev, expect, 2e-2), "f32 std_dev near reference");
            rows++;
        }
    }
    fclose(f);
    CHECK(rows >= 10, "at least ten reference rows replayed");
}

/* Near limits, unavailable fields and errors that leave outputs alone. */
static void test_notes(void) {
    rm_measured_out o = {-1, -1, -1};
    const char *detail = NULL;
    int32_t st = rm_friction_colebrook_u((rm_measured){1e5, 1e3}, (rm_measured){1e-5, 1e-5}, &o, &detail);
    CHECK(st == 0, "near_limit call succeeds");
    CHECK(o.note == RM_FRICTION_NOTE_NEAR_LIMIT + 256 * 2, "near_limit note names ed");
    CHECK(strcmp(rm_friction_note_text(o.note), "near_limit") == 0, "note text");
}

static void test_errors(void) {
    int k;
    for (k = 0; k < COUNT; k++) {
        const Entry *e = &TABLE[k];
        double s[6], x[6];
        int i;
        rm_measured_out o = {-7, -7, -7};
        rm_measured_out_f32 of = {-7, -7, -7};
        const char *detail = NULL;
        int32_t st;
        sd_of(e, 1e-3, s);
        CHECK(e->m64(e->x, s, NULL, &detail) == RM_FRICTION_NULL_POINTER, "NULL out");
        CHECK(e->m32(e->x, s, NULL, NULL) == RM_FRICTION_NULL_POINTER, "NULL out f32");
        for (i = 0; i < e->n; i++) {
            double bad = s[i];
            s[i] = -1.0;
            detail = NULL;
            st = e->m64(e->x, s, &o, &detail);
            CHECK(st == RM_FRICTION_BAD_STD_DEV + 256 * (i + 1), e->name);
            CHECK(detail && strcmp(detail, "std_dev") == 0, "detail names std_dev");
            st = e->m32(e->x, s, &of, &detail);
            CHECK(st == RM_FRICTION_BAD_STD_DEV + 256 * (i + 1), e->name);
            s[i] = bad;
        }
        s[0] = NAN;
        CHECK(e->m64(e->x, s, &o, NULL) != 0, "NaN std_dev");
        sd_of(e, 1e-3, s);
        for (i = 0; i < e->n; i++) x[i] = e->x[i];
        x[0] = -1.0;
        st = e->m64(x, s, &o, &detail);
        CHECK(st != 0, "invalid nominal value fails");
        st = e->m32(x, s, &of, &detail);
        CHECK(st != 0, "invalid nominal value fails f32");
        CHECK(o.value == -7 && o.std_dev == -7 && o.note == -7, "f64 output unchanged");
        CHECK(of.value == -7 && of.std_dev == -7 && of.note == -7, "f32 output unchanged");
    }
}

/* Four threads, each with its own success, warning and error case, many times. */
typedef struct { int id; int bad; } Job;

static void *worker(void *arg) {
    Job *j = (Job *)arg;
    int i;
    for (i = 0; i < 2000 && !j->bad; i++) {
        rm_measured_out o = {-1, -1, -1};
        rm_measured_out_f32 of = {-1, -1, -1};
        const char *detail = NULL;
        double ed = 1e-4 * (1 + j->id);
        int32_t st = rm_friction_colebrook_u((rm_measured){1e5, 1e3}, (rm_measured){ed, 1e-6}, &o, &detail);
        if (st != 0 || o.note != 0 || !(o.value > 0) || strcmp(rm_friction_note_text(o.note), "none") != 0) j->bad = 1;
        st = rm_friction_colebrook_u((rm_measured){1e5, 1e3}, (rm_measured){1e-5, 1e-5}, &o, &detail);
        if (st != 0 || o.note != RM_FRICTION_NOTE_NEAR_LIMIT + 512 || strcmp(rm_friction_note_text(o.note), "near_limit") != 0) j->bad = 1;
        st = rm_friction_colebrook_f32_u((rm_measured_f32){1e5f, -1.0f}, (rm_measured_f32){1e-4f, 0.0f}, &of, &detail);
        if (st != RM_FRICTION_BAD_STD_DEV + 256 || strcmp(detail, "std_dev") != 0 || of.note != -1) j->bad = 1;
        st = rm_friction_darcy_weisbach_f32_u((rm_measured_f32){0.02f, 0.0f}, (rm_measured_f32){100.0f, 0.0f},
            (rm_measured_f32){0.1f, 0.0f}, (rm_measured_f32){1000.0f, 0.0f}, (rm_measured_f32){2.0f + (float)j->id, 0.0f}, &of, &detail);
        if (st != 0 || of.std_dev != 0 || !(of.value > 0)) j->bad = 1;
    }
    return NULL;
}

static void test_threads(void) {
    pthread_t t[4];
    Job jobs[4];
    int i;
    for (i = 0; i < 4; i++) {
        jobs[i].id = i;
        jobs[i].bad = 0;
        CHECK(pthread_create(&t[i], NULL, worker, &jobs[i]) == 0, "thread starts");
    }
    for (i = 0; i < 4; i++) {
        pthread_join(t[i], NULL);
        CHECK(!jobs[i].bad, "thread saw its own values, notes and details");
    }
}

int main(int argc, char **argv) {
    CHECK(sizeof(rm_measured_out) == 24, "layout");
    test_coverage();
    if (argc > 1) test_replay(argv[1]);
    else CHECK(0, "reference path argument");
    test_notes();
    test_errors();
    test_threads();
    if (failures) {
        printf("%d failures\n", failures);
        return 1;
    }
    printf("measured: %d functions, both precisions, ok\n", COUNT);
    return 0;
}
