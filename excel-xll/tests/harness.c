/* Windows console harness: plays the Excel host for the XLL and checks registration and UDFs.
 * Usage: harness.exe <xll> [<results.tsv> <fixtures dir>] (the last two are for later rows). */
#include <windows.h>

#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_fluid_friction.h"
#include "udf_table.h"
#include "xll_abi.h"

#define MAX_CALLS 16
#define TEXT_CAP 256

struct reg_call {
  char proc[TEXT_CAP];
  char types[TEXT_CAP];
  char name[TEXT_CAP];
};

static struct reg_call reg_calls[MAX_CALLS];
static int reg_total;
static int failures;

typedef XLOPER12 *(__stdcall *udf2_fn)(double, double);
typedef XLOPER12 *(__stdcall *udf3_fn)(double, double, double);

static void check(int ok, const char *what) {
  if (!ok) {
    failures++;
    (void)printf("FAIL: %s\n", what);
  }
}

static void narrow(const XLOPER12 *x, char *out) {
  size_t n = 0;
  if (x->xltype == xltypeStr && x->val.str != NULL) {
    n = (size_t)x->val.str[0];
    if (n > TEXT_CAP - 1) {
      n = TEXT_CAP - 1;
    }
    for (size_t i = 0; i < n; i++) {
      out[i] = (char)x->val.str[i + 1];
    }
  }
  out[n] = '\0';
}

__declspec(dllexport) int __stdcall MdCallBack12(int xlfn, int count, XLOPER12 **opers,
                                                 XLOPER12 *res);

__declspec(dllexport) int __stdcall MdCallBack12(int xlfn, int count, XLOPER12 **opers,
                                                 XLOPER12 *res) {
  static XCHAR module_name[] = {11, 'h', 'a', 'r', 'n', 'e', 's', 's', '.', 'x', 'l', 'l'};
  if (xlfn == xlGetName && res != NULL) {
    res->xltype = xltypeStr | xlbitDLLFree;
    res->val.str = module_name;
    return xlretSuccess;
  }
  if (xlfn == xlfRegister && count >= 4 && reg_total < MAX_CALLS) {
    struct reg_call *call = &reg_calls[reg_total++];
    narrow(opers[1], call->proc);
    narrow(opers[2], call->types);
    narrow(opers[3], call->name);
    if (res != NULL) {
      res->xltype = xltypeNum;
      res->val.num = 1.0;
    }
    return xlretSuccess;
  }
  return xlretSuccess; /* xlFree and others: nothing to do */
}

static void check_registration(void) {
  check((size_t)reg_total == UDF_ROW_COUNT, "one xlfRegister call per table row");
  for (size_t i = 0; i < UDF_ROW_COUNT; i++) {
    char name[TEXT_CAP];
    int found = 0;
    (void)snprintf(name, sizeof name, "FLUIDFRICTION.%s", udf_rows[i].id);
    for (int j = 0; j < reg_total; j++) {
      if (strcmp(reg_calls[j].proc, udf_rows[i].proc) == 0) {
        found++;
        check(strcmp(reg_calls[j].types, udf_rows[i].types) == 0, "type text registered");
        check(strcmp(reg_calls[j].name, name) == 0, "Excel name registered");
      }
    }
    check(found == 1, "row registered once");
  }
}

static void *find_proc(HMODULE xll, const char *name) {
  FARPROC proc = GetProcAddress(xll, name);
  void *fn = NULL;
  check(proc != NULL, name);
  if (proc != NULL) {
    memcpy((void *)&fn, (const void *)&proc, sizeof fn);
  }
  return fn;
}

static void check_udfs(HMODULE xll) {
  udf2_fn ff = NULL;
  udf3_fn with = NULL;
  const void *p = find_proc(xll, "ff_friction_factor");
  const void *q = find_proc(xll, "ff_friction_factor_with");
  double want = 0.0;
  uint64_t want_bits;
  uint64_t got_bits;
  const XLOPER12 *r;
  for (size_t i = 0; i < UDF_ROW_COUNT; i++) {
    (void)find_proc(xll, udf_rows[i].proc);
  }
  if (p == NULL || q == NULL) {
    return;
  }
  memcpy((void *)&ff, (const void *)&p, sizeof ff);
  memcpy((void *)&with, (const void *)&q, sizeof with);
  check(rm_friction_friction_factor(1e5, 1e-4, &want) == RM_FRICTION_OK, "reference value");
  r = ff(1e5, 1e-4);
  check(r->xltype == xltypeNum, "ff_friction_factor gives a number");
  memcpy(&want_bits, &want, sizeof want_bits);
  memcpy(&got_bits, &r->val.num, sizeof got_bits);
  check(want_bits == got_bits, "ff_friction_factor bits equal the C library");
  r = ff(-1.0, 1e-4);
  check(r->xltype == xltypeErr && r->val.err == xlerrNum, "re = -1 gives #NUM!");
  r = with(99.0, 1e5, 1e-4);
  check(r->xltype == xltypeErr && r->val.err == xlerrValue, "method 99 gives #VALUE!");
  r = with((double)RM_FRICTION_METHOD_HAALAND, 1e5, 1e-4);
  check(r->xltype == xltypeNum, "method Haaland gives a number");
}

int main(int argc, char **argv) {
  HMODULE xll;
  typedef int(__stdcall * open_fn)(void);
  open_fn open_proc = NULL;
  const void *p;
  wchar_t path[MAX_PATH];
  if (argc < 2 || MultiByteToWideChar(CP_ACP, 0, argv[1], -1, path, MAX_PATH) == 0) {
    (void)fprintf(stderr, "usage: harness <xll> [<results.tsv> <fixtures dir>]\n");
    return 2;
  }
  xll = LoadLibraryW(path);
  if (xll == NULL) {
    (void)fprintf(stderr, "cannot load %s\n", argv[1]);
    return 2;
  }
  p = find_proc(xll, "xlAutoOpen");
  if (p != NULL) {
    memcpy((void *)&open_proc, (const void *)&p, sizeof open_proc);
    check(open_proc() == 1, "xlAutoOpen returns 1");
    check_registration();
    check_udfs(xll);
  }
  (void)printf("harness: %zu rows, %d registered, %d failures\n", UDF_ROW_COUNT, reg_total,
               failures);
  return failures == 0 ? 0 : 1;
}
