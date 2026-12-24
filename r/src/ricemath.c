/* .Call wrappers over the C library of capi/. Copyright (c) 2026 Kevin J. Rice. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdint.h>
#include <string.h>

#include "ricemath_fluid_friction.h"
#include "ricemath_fluid_friction_uncertain.h"

typedef int32_t (*d1)(double, double *);
typedef int32_t (*d2)(double, double, double *);
typedef int32_t (*d5)(double, double, double, double, double, double *);
typedef int32_t (*d6)(double, double, double, double, double, double, double *);
typedef int32_t (*s1)(float, float *);
typedef int32_t (*s2)(float, float, float *);
typedef int32_t (*s5)(float, float, float, float, float, float *);
typedef int32_t (*s6)(float, float, float, float, float, float, float *);

typedef struct {
  const char *name;
  int n;
  union { d1 a1; d2 a2; d5 a5; d6 a6; } d;
  union { s1 a1; s2 a2; s5 a5; s6 a6; } f;
} entry;

#define E(arity, nm) {#nm, arity, {.a##arity = rm_friction_##nm}, {.a##arity = rm_friction_##nm##_f32}},
#define TWO(X) X(colebrook) X(clamond) X(moody) X(alshul_1952) X(wood_1966) X(churchill_1973) \
  X(eck_1973) X(jain_1976) X(swamee_jain_1976) X(churchill_1977) X(chen_1979) X(round_1980) \
  X(shacham_1980) X(barr_1981) X(zigrang_sylvester_1) X(zigrang_sylvester_2) X(haaland) \
  X(serghides_1) X(serghides_2) X(tsal_1989) X(manadilli_1997) X(romeo_2002) \
  X(sonnad_goudar_2006) X(rao_kumar_2007) X(buzzelli_2008) X(avci_karagoz_2009) \
  X(papaevangelo_2010) X(brkic_2011_1) X(brkic_2011_2) X(fang_2011) X(friction_factor) \
  X(rectangular_hydraulic_diameter) X(annular_hydraulic_diameter)
#define TWO_E(nm) E(2, nm)
#define ONE_E(nm) E(1, nm)

static const entry TABLE[] = {
  TWO(TWO_E)
  ONE_E(laminar) ONE_E(blasius) ONE_E(prandtl_von_karman_nikuradse) ONE_E(von_karman) \
  ONE_E(rectangular_laminar_product) ONE_E(annular_laminar_product)
  E(5, darcy_weisbach) E(6, one_phase_dp)
};
#define TABLE_LEN (sizeof TABLE / sizeof TABLE[0])

/* Call one entry for one set of inputs. */
static int32_t call_entry(const entry *e, int f32, const double *a, double *out) {
  int32_t st;
  if (f32) {
    float o = 0.0f;
    switch (e->n) {
      case 1: st = e->f.a1((float)a[0], &o); break;
      case 2: st = e->f.a2((float)a[0], (float)a[1], &o); break;
      case 5: st = e->f.a5((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], &o); break;
      default: st = e->f.a6((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], &o); break;
    }
    if (st == RM_FRICTION_OK) *out = (double)o;
  } else {
    switch (e->n) {
      case 1: st = e->d.a1(a[0], out); break;
      case 2: st = e->d.a2(a[0], a[1], out); break;
      case 5: st = e->d.a5(a[0], a[1], a[2], a[3], a[4], out); break;
      default: st = e->d.a6(a[0], a[1], a[2], a[3], a[4], a[5], out); break;
    }
  }
  return st;
}

/* Common length of the argument vectors: each has this length or length 1. */
static R_xlen_t common_length(SEXP args, int count) {
  R_xlen_t n = 1;
  for (int i = 0; i < count; i++) {
    R_xlen_t len = XLENGTH(VECTOR_ELT(args, i));
    if (len == 0) return 0;
    if (len != 1) {
      if (n != 1 && n != len) Rf_error("the inputs must have the same length, or length 1");
      n = len;
    }
  }
  return n;
}

static SEXP make_result(R_xlen_t n, SEXP *status) {
  SEXP res = PROTECT(Rf_allocVector(VECSXP, 2));
  SEXP names = PROTECT(Rf_allocVector(STRSXP, 2));
  SET_STRING_ELT(names, 0, Rf_mkChar("value"));
  SET_STRING_ELT(names, 1, Rf_mkChar("status"));
  Rf_setAttrib(res, R_NamesSymbol, names);
  SET_VECTOR_ELT(res, 0, Rf_allocVector(REALSXP, n));
  *status = Rf_allocVector(INTSXP, n);
  SET_VECTOR_ELT(res, 1, *status);
  UNPROTECT(2);
  return res;
}

/* Run the same call over each element. The value is NA where the status is not 0. */
static void run(SEXP res, SEXP status, R_xlen_t n, int count, SEXP args, const entry *e, int f32,
                int method) {
  double a[6] = {0, 0, 0, 0, 0, 0};
  SEXP value = VECTOR_ELT(res, 0);
  for (R_xlen_t k = 0; k < n; k++) {
    for (int i = 0; i < count; i++) {
      SEXP v = VECTOR_ELT(args, i);
      a[i] = REAL(v)[XLENGTH(v) == 1 ? 0 : k];
    }
    double out = 0.0;
    int32_t st;
    if (e != NULL) {
      st = call_entry(e, f32, a, &out);
    } else if (f32) {
      float o = 0.0f;
      st = rm_friction_friction_factor_with_f32(method, (float)a[0], (float)a[1], &o);
      if (st == RM_FRICTION_OK) out = (double)o;
    } else {
      st = rm_friction_friction_factor_with(method, a[0], a[1], &out);
    }
    REAL(value)[k] = st == RM_FRICTION_OK ? out : NA_REAL;
    INTEGER(status)[k] = (int)st;
  }
}

static void check_args(SEXP args, int count) {
  if (TYPEOF(args) != VECSXP || XLENGTH(args) != count) Rf_error("wrong number of inputs");
  for (int i = 0; i < count; i++)
    if (TYPEOF(VECTOR_ELT(args, i)) != REALSXP) Rf_error("inputs must be double vectors");
}

SEXP rm_call(SEXP name, SEXP f32, SEXP args) {
  if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1) Rf_error("name must be one string");
  const char *nm = CHAR(STRING_ELT(name, 0));
  const entry *e = NULL;
  for (size_t i = 0; i < TABLE_LEN; i++)
    if (strcmp(TABLE[i].name, nm) == 0) e = &TABLE[i];
  if (e == NULL) Rf_error("unknown function %s", nm);
  check_args(args, e->n);
  R_xlen_t n = common_length(args, e->n);
  SEXP status;
  SEXP res = PROTECT(make_result(n, &status));
  run(res, status, n, e->n, args, e, Rf_asLogical(f32) == 1, 0);
  UNPROTECT(1);
  return res;
}

SEXP rm_call_with(SEXP method, SEXP f32, SEXP args) {
  check_args(args, 2);
  R_xlen_t n = common_length(args, 2);
  SEXP status;
  SEXP res = PROTECT(make_result(n, &status));
  run(res, status, n, 2, args, NULL, Rf_asLogical(f32) == 1, Rf_asInteger(method));
  UNPROTECT(1);
  return res;
}

SEXP rm_status_info(SEXP status) {
  int s = Rf_asInteger(status);
  SEXP res = PROTECT(Rf_allocVector(VECSXP, 3));
  SET_VECTOR_ELT(res, 0, Rf_ScalarInteger(rm_friction_status_kind(s)));
  SET_VECTOR_ELT(res, 1, Rf_ScalarInteger(rm_friction_status_input(s)));
  const char *nm = rm_friction_status_name(s);
  SET_VECTOR_ELT(res, 2, Rf_mkString(nm != NULL ? nm : ""));
  UNPROTECT(1);
  return res;
}


/* Uncertainty: one _propagate call over arrays. Names follow the plain table; method < 0 means a named entry. */
typedef int32_t (*pd)(const double *, const double *, const double *, double *, double *, int32_t *, double *, const char **);
typedef int32_t (*ps)(const float *, const float *, const float *, float *, float *, int32_t *, float *, const char **);
typedef struct { const char *name; int n; pd d; ps f; } pentry;
#define P(nm, k) {#nm, k, rm_friction_##nm##_propagate, rm_friction_##nm##_propagate_f32},
#define P2(nm) P(nm, 2)
static const pentry PTABLE[] = {
  TWO(P2) P(laminar, 1) P(blasius, 1) P(prandtl_von_karman_nikuradse, 1) P(von_karman, 1)
  P(darcy_weisbach, 5) P(one_phase_dp, 6)
};
#define PTABLE_LEN (sizeof PTABLE / sizeof PTABLE[0])

/* rm_propagate(name, f32, method, x, std_dev, correlation or NULL): list(status, value, std_dev, note, grad, detail). */
SEXP rm_propagate(SEXP name, SEXP f32, SEXP method, SEXP x, SEXP sd, SEXP corr) {
  if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1) Rf_error("name must be one string");
  const char *nm = CHAR(STRING_ELT(name, 0));
  int with = strcmp(nm, "friction_factor_with") == 0;
  const pentry *e = NULL;
  for (size_t i = 0; i < PTABLE_LEN; i++)
    if (strcmp(PTABLE[i].name, nm) == 0) e = &PTABLE[i];
  int n = with ? 2 : (e != NULL ? e->n : -1);
  if (n < 0) Rf_error("unknown function %s", nm);
  if (TYPEOF(x) != REALSXP || TYPEOF(sd) != REALSXP || XLENGTH(x) != n || XLENGTH(sd) != n)
    Rf_error("x and std_dev must be double vectors of length %d", n);
  int has_corr = TYPEOF(corr) == REALSXP;
  if (has_corr && XLENGTH(corr) != (R_xlen_t)n * n) Rf_error("correlation must have %d values", n * n);
  int use32 = Rf_asLogical(f32) == 1;
  double v = 0, s = 0, g[6] = {0, 0, 0, 0, 0, 0};
  int32_t note = 0, st;
  const char *detail = NULL;
  if (use32) {
    float xs[6], ss[6], cs[36], fv = 0, fs = 0, fg[6] = {0, 0, 0, 0, 0, 0};
    for (int i = 0; i < n; i++) { xs[i] = (float)REAL(x)[i]; ss[i] = (float)REAL(sd)[i]; }
    if (has_corr) for (int i = 0; i < n * n; i++) cs[i] = (float)REAL(corr)[i];
    st = with ? rm_friction_friction_factor_with_propagate_f32(Rf_asInteger(method), xs, ss, has_corr ? cs : NULL, &fv, &fs, &note, fg, &detail)
              : e->f(xs, ss, has_corr ? cs : NULL, &fv, &fs, &note, fg, &detail);
    v = fv; s = fs;
    for (int i = 0; i < n; i++) g[i] = fg[i];
  } else {
    st = with ? rm_friction_friction_factor_with_propagate(Rf_asInteger(method), REAL(x), REAL(sd), has_corr ? REAL(corr) : NULL, &v, &s, &note, g, &detail)
              : e->d(REAL(x), REAL(sd), has_corr ? REAL(corr) : NULL, &v, &s, &note, g, &detail);
  }
  SEXP res = PROTECT(Rf_allocVector(VECSXP, 6));
  SEXP gr = PROTECT(Rf_allocVector(REALSXP, n));
  for (int i = 0; i < n; i++) REAL(gr)[i] = g[i];
  SET_VECTOR_ELT(res, 0, Rf_ScalarInteger((int)st));
  SET_VECTOR_ELT(res, 1, Rf_ScalarReal(v));
  SET_VECTOR_ELT(res, 2, Rf_ScalarReal(s));
  SET_VECTOR_ELT(res, 3, Rf_ScalarInteger((int)note));
  SET_VECTOR_ELT(res, 4, gr);
  SET_VECTOR_ELT(res, 5, Rf_mkString(detail != NULL ? detail : ""));
  UNPROTECT(2);
  return res;
}

SEXP rm_version(void) { return Rf_mkString(rm_friction_version()); }
SEXP rm_method_count(void) { return Rf_ScalarInteger(rm_friction_method_count()); }
SEXP rm_method_name(SEXP method) {
  const char *nm = rm_friction_method_name(Rf_asInteger(method));
  if (nm == NULL) Rf_error("unknown method");
  return Rf_mkString(nm);
}
SEXP rm_transition(void) { return Rf_ScalarReal(rm_friction_laminar_transition_pipe()); }

static const R_CallMethodDef CALLS[] = {
  {"rm_call", (DL_FUNC)&rm_call, 3},
  {"rm_call_with", (DL_FUNC)&rm_call_with, 3},
  {"rm_propagate", (DL_FUNC)&rm_propagate, 6},
  {"rm_status_info", (DL_FUNC)&rm_status_info, 1},
  {"rm_version", (DL_FUNC)&rm_version, 0},
  {"rm_method_count", (DL_FUNC)&rm_method_count, 0},
  {"rm_method_name", (DL_FUNC)&rm_method_name, 1},
  {"rm_transition", (DL_FUNC)&rm_transition, 0},
  {NULL, NULL, 0}};

void R_init_ricemathfluidfriction(DllInfo *dll) {
  R_registerRoutines(dll, NULL, CALLS, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
