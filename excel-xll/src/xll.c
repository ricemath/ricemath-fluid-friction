/* Excel add-in (XLL) over the static library of capi/. 64-bit Windows only. */
#include <windows.h>

#include <stdint.h>
#include <string.h>

#include "ricemath_fluid_friction.h"
#include "udf_table.h"
#include "xll_abi.h"

#define XLL_EXPORT __declspec(dllexport)
#define NAME_PREFIX "FLUIDFRICTION."
#define CATEGORY "ricemath fluid friction"
#define STR_CAP 256
#define REGISTER_FIXED 10
#define MAX_OPERS (REGISTER_FIXED + UDF_MAX_ARGS)

XLL_EXPORT int __stdcall xlAutoOpen(void);
XLL_EXPORT int __stdcall xlAutoClose(void);
XLL_EXPORT XLOPER12 *__stdcall xlAddInManagerInfo12(const XLOPER12 *action);
XLL_EXPORT XLOPER12 *__stdcall ff_friction_factor(double re, double ed);
XLL_EXPORT XLOPER12 *__stdcall ff_friction_factor_with(double method, double re, double ed);
XLL_EXPORT XLOPER12 *__stdcall ff_darcy_weisbach(double fd, double l, double d, double rho,
                                                 double v);
XLL_EXPORT XLOPER12 *__stdcall ff_one_phase_dp(double m, double rho, double mu, double d,
                                               double roughness, double l);

typedef XLOPER12 *xll_result;

#define DECL_RE(n) XLL_EXPORT xll_result __stdcall ff_##n(double re);
#define DECL_ED(n) XLL_EXPORT xll_result __stdcall ff_##n(double ed);
#define DECL_BOTH(n) XLL_EXPORT xll_result __stdcall ff_##n(double re, double ed);
#define DECL_X(n, s, id, help, rh, eh) DECL_##s(n)
UDF_METHODS(DECL_X)

typedef int(__stdcall *callback12_fn)(int xlfn, int count, XLOPER12 **opers, XLOPER12 *res);

static int excel12v(int xlfn, XLOPER12 *res, int count, XLOPER12 **opers) {
  FARPROC proc = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
  callback12_fn fn = NULL;
  if (proc == NULL) {
    return -1;
  }
  memcpy((void *)&fn, (const void *)&proc, sizeof fn);
  return fn(xlfn, count, opers, res);
}

/* Counted (Pascal) wide string: element 0 holds the length. */
static void set_str(XLOPER12 *x, XCHAR *buf, const char *text) {
  size_t n = 0;
  const char *p = text;
  while (*p != 0 && n < STR_CAP - 1) {
    buf[n + 1] = (XCHAR)(unsigned char)*p;
    p++;
    n++;
  }
  buf[0] = (XCHAR)n;
  x->xltype = xltypeStr;
  x->val.str = buf;
}

static void register_row(const struct udf_row *row, const XLOPER12 *module) {
  XLOPER12 opers[MAX_OPERS];
  XCHAR bufs[MAX_OPERS][STR_CAP];
  XLOPER12 *ptrs[MAX_OPERS];
  XLOPER12 result;
  char name[STR_CAP];
  int count = REGISTER_FIXED + row->nargs;
  const char *texts[REGISTER_FIXED] = {NULL, row->proc, row->types, name, row->arg_names,
                                       NULL, CATEGORY, NULL, NULL, row->help};
  memset(opers, 0, sizeof opers);
  memset(bufs, 0, sizeof bufs);
  (void)strcpy(name, NAME_PREFIX);
  (void)strncat(name, row->id, sizeof name - sizeof NAME_PREFIX);
  for (int i = 0; i < count; i++) {
    ptrs[i] = &opers[i];
    if (i >= REGISTER_FIXED) {
      set_str(&opers[i], bufs[i], row->arg_help[i - REGISTER_FIXED]);
    } else if (texts[i] != NULL) {
      set_str(&opers[i], bufs[i], texts[i]);
    } else {
      opers[i].xltype = xltypeMissing;
    }
  }
  opers[0] = *module;
  ptrs[0] = &opers[0];
  opers[5].xltype = xltypeNum; /* macro type 1: function */
  opers[5].val.num = 1.0;
  memset(&result, 0, sizeof result);
  (void)excel12v(xlfRegister, &result, count, ptrs);
  (void)excel12v(xlFree, NULL, 1, (XLOPER12 *[]){&result});
}

XLL_EXPORT int __stdcall xlAutoOpen(void) {
  XLOPER12 module;
  XLOPER12 *arg = NULL;
  memset(&module, 0, sizeof module);
  if (GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12") == NULL) {
    return 0;
  }
  if (excel12v(xlGetName, &module, 0, &arg) != xlretSuccess) {
    return 0;
  }
  for (size_t i = 0; i < UDF_ROW_COUNT; i++) {
    register_row(&udf_rows[i], &module);
  }
  (void)excel12v(xlFree, NULL, 1, (XLOPER12 *[]){&module});
  return 1;
}

XLL_EXPORT int __stdcall xlAutoClose(void) { return 1; }

XLL_EXPORT XLOPER12 *__stdcall xlAddInManagerInfo12(const XLOPER12 *action) {
  static _Thread_local XLOPER12 info;
  static _Thread_local XCHAR buf[STR_CAP];
  memset(&info, 0, sizeof info);
  if (action != NULL && action->xltype == xltypeNum && action->val.num == 1.0) {
    set_str(&info, buf, CATEGORY);
  } else {
    info.xltype = xltypeErr;
    info.val.err = xlerrValue;
  }
  return &info;
}

static _Thread_local XLOPER12 udf_result;

static XLOPER12 *finish(int32_t status, double value) {
  memset(&udf_result, 0, sizeof udf_result);
  if (status == RM_FRICTION_OK) {
    udf_result.xltype = xltypeNum;
    udf_result.val.num = value;
  } else {
    int32_t kind = rm_friction_status_kind(status);
    udf_result.xltype = xltypeErr;
    udf_result.val.err = (kind == RM_FRICTION_INVALID_INPUT || kind == RM_FRICTION_NO_VALUE)
                             ? xlerrNum
                             : xlerrValue;
  }
  return &udf_result;
}

XLL_EXPORT XLOPER12 *__stdcall ff_friction_factor(double re, double ed) {
  double out = 0.0;
  int32_t status = rm_friction_friction_factor(re, ed, &out);
  return finish(status, out);
}

XLL_EXPORT XLOPER12 *__stdcall ff_friction_factor_with(double method, double re, double ed) {
  double out = 0.0;
  int32_t status = RM_FRICTION_UNKNOWN_METHOD;
  if (method >= 0.0 && method < (double)RM_FRICTION_METHOD_COUNT) {
    status = rm_friction_friction_factor_with((int32_t)method, re, ed, &out);
  }
  return finish(status, out);
}

XLL_EXPORT XLOPER12 *__stdcall ff_darcy_weisbach(double fd, double l, double d, double rho,
                                                 double v) {
  double out = 0.0;
  int32_t status = rm_friction_darcy_weisbach(fd, l, d, rho, v, &out);
  return finish(status, out);
}

XLL_EXPORT XLOPER12 *__stdcall ff_one_phase_dp(double m, double rho, double mu, double d,
                                               double roughness, double l) {
  double out = 0.0;
  int32_t status = rm_friction_one_phase_dp(m, rho, mu, d, roughness, l, &out);
  return finish(status, out);
}

/* One shared helper per argument shape of the method UDFs. */
static XLOPER12 *call1(int32_t (*fn)(double, double *), double x) {
  double out = 0.0;
  int32_t status = fn(x, &out);
  return finish(status, out);
}

static XLOPER12 *call2(int32_t (*fn)(double, double, double *), double re, double ed) {
  double out = 0.0;
  int32_t status = fn(re, ed, &out);
  return finish(status, out);
}

#define DEF_RE(n) \
  XLL_EXPORT xll_result __stdcall ff_##n(double re) { return call1(rm_friction_##n, re); }
#define DEF_ED(n) \
  XLL_EXPORT xll_result __stdcall ff_##n(double ed) { return call1(rm_friction_##n, ed); }
#define DEF_BOTH(n) \
  XLL_EXPORT xll_result __stdcall ff_##n(double re, double ed) { return call2(rm_friction_##n, re, ed); }
#define DEF_X(n, s, id, help, rh, eh) DEF_##s(n)
UDF_METHODS(DEF_X)

/* Laminar flow in ducts. */
XLL_EXPORT xll_result __stdcall ff_rectangular_laminar_product(double aspect_ratio);
XLL_EXPORT xll_result __stdcall ff_annular_laminar_product(double radius_ratio);
XLL_EXPORT xll_result __stdcall ff_rectangular_hydraulic_diameter(double width, double height);
XLL_EXPORT xll_result __stdcall ff_annular_hydraulic_diameter(double inner_radius,
                                                              double outer_radius);
XLL_EXPORT xll_result __stdcall ff_laminar_transition_pipe(void);

XLL_EXPORT xll_result __stdcall ff_rectangular_laminar_product(double aspect_ratio) {
  return call1(rm_friction_rectangular_laminar_product, aspect_ratio);
}

XLL_EXPORT xll_result __stdcall ff_annular_laminar_product(double radius_ratio) {
  return call1(rm_friction_annular_laminar_product, radius_ratio);
}

XLL_EXPORT xll_result __stdcall ff_rectangular_hydraulic_diameter(double width, double height) {
  return call2(rm_friction_rectangular_hydraulic_diameter, width, height);
}

XLL_EXPORT xll_result __stdcall ff_annular_hydraulic_diameter(double inner_radius,
                                                              double outer_radius) {
  return call2(rm_friction_annular_hydraulic_diameter, inner_radius, outer_radius);
}

XLL_EXPORT xll_result __stdcall ff_laminar_transition_pipe(void) {
  return finish(RM_FRICTION_OK, rm_friction_laminar_transition_pipe());
}
