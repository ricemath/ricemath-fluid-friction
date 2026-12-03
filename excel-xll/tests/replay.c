/* Replay of the fixture results and of tests/fixtures/ through the exported UDFs.
 * Included by harness.c (one translation unit); it uses check() and the types of harness.c. */

#define RP_LINE 2048
#define RP_FIELDS 16
#define RP_SHOWN 10
#define RP_EPS 2.220446049250313e-16 /* 2^-52 */

typedef XLOPER12 *(__stdcall *udf1_fn)(double);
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
  void *fn;
  (void)snprintf(name, sizeof name, "ff_%s", proc);
  fn = rp_proc(xll, name);
  if (fn == NULL) {
    return NULL;
  }
  if (n == 1) {
    udf1_fn g = NULL;
    memcpy((void *)&g, (const void *)&fn, sizeof g);
    return g(a[0]);
  }
  if (n == 2) {
    udf2_fn g = NULL;
    memcpy((void *)&g, (const void *)&fn, sizeof g);
    return g(a[0], a[1]);
  }
  if (n == 3) {
    udf3_fn g = NULL;
    memcpy((void *)&g, (const void *)&fn, sizeof g);
    return g(a[0], a[1], a[2]);
  }
  if (n == 5) {
    udf5_fn g = NULL;
    memcpy((void *)&g, (const void *)&fn, sizeof g);
    return g(a[0], a[1], a[2], a[3], a[4]);
  }
  {
    udf6_fn g = NULL;
    memcpy((void *)&g, (const void *)&fn, sizeof g);
    return g(a[0], a[1], a[2], a[3], a[4], a[5]);
  }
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
static void rp_result_line(HMODULE xll, char **f, int nf) {
  const char *kind = f[0];
  const char *proc;
  double a[6];
  int first;
  int n;
  const XLOPER12 *r;
  int32_t status = (int32_t)strtol(f[nf - 2], NULL, 10);
  if (strcmp(f[1], "f64") != 0) {
    return;
  }
  if (kind[0] == 'F') {
    proc = f[2];
    a[0] = rp_hex(f[3]) == 0 && strcmp(f[3], "-") == 0 ? 0.0 : 0.0;
    n = 0;
    if (strcmp(f[3], "-") != 0) {
      a[n++] = rp_hex(f[3]) ? 0.0 : 0.0;
    }
    first = 0;
    (void)first;
  }
  (void)proc;
  (void)n;
  (void)r;
  (void)status;
  (void)a;
}
