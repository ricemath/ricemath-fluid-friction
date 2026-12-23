/* Replay of the fixture results and of tests/fixtures/ through the exported UDFs.
 * Included by harness.c (one translation unit); it uses check() and the types of harness.c. */

#define RP_LINE 2048
#define RP_FIELDS 16
#define RP_SHOWN 10
#define RP_EPS 2.220446049250313e-16 /* 2^-52 */

typedef XLOPER12 *(__stdcall *udf1_fn)(double);
typedef XLOPER12 *(__stdcall *udf2_fn)(double, double);
typedef XLOPER12 *(__stdcall *udf3_fn)(double, double, double);
typedef XLOPER12 *(__stdcall *udf6_fn)(double, double, double, double, double, double);
typedef XLOPER12 *(__stdcall *udf5_fn)(double, double, double, double, double);

static int rp_shown;
static long rp_lines;

static void rp_diff(long line, const char *func, const char *why) {
  failures++;
  if (rp_shown < RP_SHOWN) {
    rp_shown++;
    (void)printf("DIFF line %ld %s: %s\n", line, func, why);
  }
}

/* Splits a line at tabs in place; returns the field count. */
static int rp_split(char *line, char **f) {
  int n = 0;
  char *p = line;
  f[n++] = p;
  while (*p != '\0' && *p != '\n' && *p != '\r') {
    if (*p == '\t' && n < RP_FIELDS) {
      *p = '\0';
      f[n++] = p + 1;
    }
    p++;
  }
  *p = '\0';
  return n;
}

static double rp_num(const char *s, double fallback) {
  return strcmp(s, "-") == 0 ? fallback : strtod(s, NULL);
}

static uint64_t rp_hex(const char *s) { return (uint64_t)strtoull(s, NULL, 16); }

static void *rp_proc(HMODULE xll, const char *name) {
  FARPROC p = GetProcAddress(xll, name);
  void *fn = NULL;
  if (p != NULL) {
    memcpy((void *)&fn, (const void *)&p, sizeof fn);
  }
  return fn;
}

/* Calls the UDF by name with n arguments (1, 2, 3, 5 or 6 doubles). */
static const XLOPER12 *rp_call(HMODULE xll, const char *proc, int n, const double *a) {
  char name[TEXT_CAP];
  const void *fn;
  (void)snprintf(name, sizeof name, "ff_%s", proc);
  fn = rp_proc(xll, name);
  if (fn == NULL) {
    return NULL;
  }
  double v[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
  for (int i = 0; i < n && i < 6; i++) {
    v[i] = a[i];
  }
  if (n == 1) {
    udf1_fn g = NULL;
    memcpy((void *)&g, (const void *)&fn, sizeof g);
    return g(v[0]);
  }
  if (n == 2) {
    udf2_fn g = NULL;
    memcpy((void *)&g, (const void *)&fn, sizeof g);
    return g(v[0], v[1]);
  }
  if (n == 3) {
    udf3_fn g = NULL;
    memcpy((void *)&g, (const void *)&fn, sizeof g);
    return g(v[0], v[1], v[2]);
  }
  if (n == 5) {
    udf5_fn g = NULL;
    memcpy((void *)&g, (const void *)&fn, sizeof g);
    return g(v[0], v[1], v[2], v[3], v[4]);
  }
  if (n == 6) {
    udf6_fn g = NULL;
    memcpy((void *)&g, (const void *)&fn, sizeof g);
    return g(v[0], v[1], v[2], v[3], v[4], v[5]);
  }
  return NULL;
}

static int32_t rp_method_number(const char *name) {
  for (int32_t i = 0; i < RM_FRICTION_METHOD_COUNT; i++) {
    if (strcmp(rm_friction_method_name(i), name) == 0) {
      return i;
    }
  }
  return 99; /* unknown method */
}

/* One results line: status 0 needs the same bits, another status the mapped error. */
static double rp_bits_to_double(const char *hex) {
  uint64_t bits = rp_hex(hex);
  double d;
  memcpy(&d, &bits, sizeof d);
  return d;
}

static void rp_check_result(const XLOPER12 *r, int32_t status, const char *expected,
                            const char *func) {
  if (r == NULL) {
    rp_diff(rp_lines, func, "no such exported UDF");
  } else if (status == RM_FRICTION_OK) {
    uint64_t got;
    memcpy(&got, &r->val.num, sizeof got);
    if (r->xltype != xltypeNum || got != rp_hex(expected)) {
      rp_diff(rp_lines, func, "bits differ");
    }
  } else {
    int32_t kind_of = rm_friction_status_kind(status);
    const int32_t want_err = (kind_of == RM_FRICTION_INVALID_INPUT || kind_of == RM_FRICTION_NO_VALUE)
                   ? xlerrNum
                   : xlerrValue;
    if (r->xltype != xltypeErr || r->val.err != want_err) {
      rp_diff(rp_lines, func, "error differs");
    }
  }
}

static long rp_result_line(HMODULE xll, char **f, int nf) {
  const char *kind = f[0];
  const char *proc = "friction_factor_with";
  double a[6] = {0};
  int n = 0;
  int first = 2; /* index of the first input field */
  const XLOPER12 *r;
  int32_t status;
  char func[TEXT_CAP];
  if (nf < 7 || strcmp(f[1], "f64") != 0) {
    return 0;
  }
  status = (int32_t)strtol(f[nf - 2], NULL, 10);
  if (kind[0] == 'F') {
    proc = f[2];
    first = 3;
  } else if (kind[0] == 'W') {
    a[n++] = (double)rp_method_number(f[2]);
    first = 3;
  } else if (kind[0] == 'P') {
    proc = "one_phase_dp";
  } else if (kind[0] == 'Q') {
    proc = "darcy_weisbach";
  } else {
    return 0;
  }
  for (int i = first; i < nf - 2 && n < 6; i++) {
    if (strcmp(f[i], "-") != 0) {
      a[n++] = rp_bits_to_double(f[i]);
    }
  }
  (void)snprintf(func, sizeof func, "%c ff_%s", kind[0], proc);
  r = rp_call(xll, proc, n, a);
  rp_check_result(r, status, f[nf - 1], func);
  return 1;
}

/* Opens path; a missing file is a failure. */
static FILE *rp_open(const char *dir, const char *file) {
  char path[TEXT_CAP];
  FILE *fp;
  (void)snprintf(path, sizeof path, "%s/%s", dir, file);
  fp = fopen(path, "r");
  if (fp == NULL) {
    (void)printf("FAIL: cannot open %s\n", path);
    failures++;
  }
  return fp;
}

/* Route O: |y - o| <= k * eps * |o|, or #NUM! for a "-" row. */
static void rp_route_o(const XLOPER12 *r, const char *o, const char *k, const char *func) {
  if (strcmp(o, "-") == 0) {
    if (r->xltype != xltypeErr || r->val.err != xlerrNum) {
      rp_diff(rp_lines, func, "no-value row gives no #NUM!");
    }
  } else {
    double want = strtod(o, NULL);
    double bound = strtod(k, NULL) * RP_EPS * fabs(want);
    if (r->xltype != xltypeNum || !(fabs(r->val.num - want) <= bound)) {
      rp_diff(rp_lines, func, "route O bound broken");
    }
  }
}

/* Calls the UDF of a friction function with the arguments its table row declares. */
static const XLOPER12 *rp_friction_row(HMODULE xll, const char *name, double re, double ed) {
  char proc[TEXT_CAP];
  double a[6] = {re, ed};
  (void)snprintf(proc, sizeof proc, "ff_%s", name);
  for (size_t i = 0; i < UDF_ROW_COUNT; i++) {
    if (strcmp(udf_rows[i].proc, proc) == 0) {
      if (strcmp(udf_rows[i].arg_names, "ed") == 0) {
        a[0] = ed;
      }
      return rp_call(xll, name, udf_rows[i].nargs, a);
    }
  }
  return NULL;
}

/* Replays one fixture table; returns the number of data rows. */
static long rp_table(HMODULE xll, const char *dir, const char *file, int pressure) {
  FILE *fp = rp_open(dir, file);
  char line[RP_LINE];
  long rows = 0;
  int header = 1;
  if (fp == NULL) {
    return 0;
  }
  rp_lines = 0;
  while (fgets(line, sizeof line, fp) != NULL) {
    int nf;
    double a[6] = {0};
    const XLOPER12 *r;
    rp_lines++;
    if (line[0] == '#') {
      continue;
    }
    char *f[RP_FIELDS];
    nf = rp_split(line, f);
    if (header) {
      header = 0;
      continue;
    }
    if (pressure && nf >= 13) {
      for (int i = 0; i < 6; i++) {
        a[i] = strtod(f[i], NULL);
      }
      r = rp_call(xll, "one_phase_dp", 6, a);
      rp_route_o(r, f[9], f[12], "one_phase_dp");
    } else if (!pressure && nf >= 8) {
      r = rp_friction_row(xll, f[0], rp_num(f[1], 1e5), rp_num(f[2], 0.0));
      if (r == NULL) {
        rp_diff(rp_lines, f[0], "no such exported UDF");
        rows++;
        continue;
      }
      rp_route_o(r, f[4], f[7], f[0]);
    } else {
      rp_diff(rp_lines, file, "short row");
      continue;
    }
    rows++;
  }
  (void)fclose(fp);
  return rows;
}

/* Duct functions against tests/data/duct_laminar.tsv, route O at 64 eps; returns the data rows. */
static long rp_duct(HMODULE xll, const char *dir) {
  FILE *fp = rp_open(dir, "../data/duct_laminar.tsv");
  char line[RP_LINE];
  long rows = 0;
  if (fp == NULL) {
    return 0;
  }
  rp_lines = 0;
  while (fgets(line, sizeof line, fp) != NULL) {
    char *f[RP_FIELDS];
    rp_lines++;
    if (line[0] == '#' || strncmp(line, "function", 8) == 0) {
      continue;
    }
    if (rp_split(line, f) >= 5) {
      const double a[2] = {strtod(f[1], NULL), strtod(f[2], NULL)};
      int n = strstr(f[0], "laminar_product") != NULL ? 1 : 2;
      const XLOPER12 *r = rp_call(xll, f[0], n, a);
      if (r == NULL) {
        rp_diff(rp_lines, f[0], "no such exported UDF");
      } else {
        rp_route_o(r, f[3], "64", f[0]);
      }
      rows++;
    }
  }
  (void)fclose(fp);
  return rows;
}

static int rp_is_num_error(const XLOPER12 *r) {
  return r != NULL && r->xltype == xltypeErr && r->val.err == xlerrNum;
}

/* One invalid input per function gives #NUM!; the transition constant equals the C library. */
static void rp_duct_edges(HMODULE xll) {
  typedef XLOPER12 *(__stdcall * udf0_fn)(void);
  const double bad1[2] = {-1.0, 0.0};
  const double bad2[2] = {-1.0, 1.0};
  const double ann[2] = {2.0, 1.0};
  const void *fn = rp_proc(xll, "ff_laminar_transition_pipe");
  udf0_fn g = NULL;
  check(rp_is_num_error(rp_call(xll, "rectangular_laminar_product", 1, bad1)),
        "rectangular_laminar_product -1 gives #NUM!");
  check(rp_is_num_error(rp_call(xll, "annular_laminar_product", 1, bad2)),
        "annular_laminar_product -1 gives #NUM!");
  check(rp_is_num_error(rp_call(xll, "rectangular_hydraulic_diameter", 2, bad2)),
        "rectangular_hydraulic_diameter -1 gives #NUM!");
  check(rp_is_num_error(rp_call(xll, "annular_hydraulic_diameter", 2, ann)),
        "annular_hydraulic_diameter inner above outer gives #NUM!");
  check(fn != NULL, "ff_laminar_transition_pipe exported");
  if (fn != NULL) {
    const XLOPER12 *r;
    memcpy((void *)&g, (const void *)&fn, sizeof g);
    r = g();
    check(r->xltype == xltypeNum && r->val.num == rm_friction_laminar_transition_pipe(),
          "transition Reynolds number equals the C library");
  }
}

static void rp_run(HMODULE xll, const char *results, const char *dir) {
  FILE *fp = fopen(results, "r");
  char line[RP_LINE];
  long replayed = 0;
  long frows;
  long prows;
  if (fp == NULL) {
    (void)printf("FAIL: cannot open results file %s\n", results);
    failures++;
  } else {
    rp_lines = 0;
    while (fgets(line, sizeof line, fp) != NULL) {
      char *f[RP_FIELDS];
      int nf = rp_split(line, f);
      rp_lines++;
      replayed += rp_result_line(xll, f, nf);
    }
    (void)fclose(fp);
  }
  (void)printf("replay: %ld result lines through the UDFs\n", replayed);
  check(replayed > 0, "results file has f64 lines");
  frows = rp_table(xll, dir, "friction.tsv", 0);
  prows = rp_table(xll, dir, "pressure.tsv", 1);
  (void)printf("replay: %ld friction rows, %ld pressure rows\n", frows, prows);
  check(frows == 4472, "friction.tsv has 4472 rows");
  check(rp_duct(xll, dir) == 57, "duct_laminar.tsv has 57 rows");
  rp_duct_edges(xll);
  check(prows == 129, "pressure.tsv has 129 rows");
}
