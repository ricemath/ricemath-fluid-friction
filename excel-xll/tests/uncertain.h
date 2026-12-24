/* Check of the _U UDFs, included by harness.c: each row of tests/data/uncertain_reference.tsv that
 * has a _U UDF must agree in value and std_dev; refused calls show the reason in the note. */
#define UREF_CAP 131072
#define UREF_FIELDS 6
#define UREF_MIN_ROWS 40

typedef XLOPER12 *(__stdcall *udf4_fn)(double, double, double, double);

static int uref_close(double a, double b) { return fabs(a - b) <= 1e-9 * fabs(b) + 1e-30; }

static double uref_num(const char *s) { return strtod(s, NULL); }

/* Splits one line at tabs in place; returns the number of fields found (at most UREF_FIELDS). */
static int uref_split(char *line, char **f) {
  int n = 0;
  char *tab = line;
  while (n < UREF_FIELDS && tab != NULL) {
    char *next = strchr(tab, '\t');
    f[n++] = tab;
    if (next != NULL) {
      *next = '\0';
    }
    tab = next != NULL ? next + 1 : NULL;
  }
  return n;
}

static int uref_is_row(const XLOPER12 *r) {
  return r->xltype == xltypeMulti && r->val.array.rows == 1 && r->val.array.columns == 3 &&
         r->val.array.lparray[2].xltype == xltypeStr;
}

/* One reference row: f holds the six tab separated fields. Returns 1 when a UDF was checked. */
static int uref_row(HMODULE xll, char *const *f) {
  char proc[64];
  char note[TEXT_CAP];
  FARPROC raw;
  const XLOPER12 *r;
  double x[2] = {0.0, 0.0};
  double g[2] = {0.0, 0.0};
  double sum = 0.0;
  int inputs = 0;
  size_t name_len = strlen(f[0]);
  if (name_len > 16 && strcmp(f[0] + name_len - 16, "_laminar_product") == 0) {
    return 0; /* no measured form */
  }
  (void)snprintf(proc, sizeof proc, "ff_%.48s_u", f[0]);
  raw = GetProcAddress(xll, proc);
  if (raw == NULL) {
    return 0;
  }
  if (strcmp(f[2], "-") == 0) {
    x[0] = uref_num(f[1]);
    g[0] = uref_num(f[4]);
    inputs = 1;
  } else if (strcmp(f[1], "-") == 0) {
    x[0] = uref_num(f[2]);
    g[0] = uref_num(f[5]);
    inputs = 1;
  } else {
    x[0] = uref_num(f[1]);
    x[1] = uref_num(f[2]);
    g[0] = uref_num(f[4]);
    g[1] = uref_num(f[5]);
    inputs = 2;
  }
  for (int i = 0; i < inputs; i++) {
    double sd = x[i] == 0.0 ? 0.0 : x[i] * 1e-6;
    sum += (g[i] * sd) * (g[i] * sd);
  }
  if (inputs == 1) {
    udf2_fn fn = NULL;
    memcpy((void *)&fn, (const void *)&raw, sizeof fn);
    r = fn(x[0], x[0] == 0.0 ? 0.0 : x[0] * 1e-6);
  } else {
    udf4_fn fn = NULL;
    memcpy((void *)&fn, (const void *)&raw, sizeof fn);
    r = fn(x[0], x[1], x[0] == 0.0 ? 0.0 : x[0] * 1e-6, x[1] == 0.0 ? 0.0 : x[1] * 1e-6);
  }
  (void)snprintf(note, sizeof note, "%s row is one row of three cells", proc);
  check(uref_is_row(r), note);
  if (!uref_is_row(r)) {
    return 1;
  }
  (void)snprintf(note, sizeof note, "%s value agrees with the reference table", proc);
  check(r->val.array.lparray[0].xltype == xltypeNum &&
            uref_close(r->val.array.lparray[0].val.num, uref_num(f[3])),
        note);
  (void)snprintf(note, sizeof note, "%s std_dev agrees with the reference table", proc);
  check(r->val.array.lparray[1].xltype == xltypeNum &&
            uref_close(r->val.array.lparray[1].val.num, sqrt(sum)),
        note);
  return 1;
}

static void uref_run(HMODULE xll, const char *dir) {
  static char text[UREF_CAP];
  char path[TEXT_CAP + 32];
  FILE *fp;
  size_t len;
  int rows = 0;
  char *line;
  char *save = NULL;
  (void)snprintf(path, sizeof path, "%s/../data/uncertain_reference.tsv", dir);
  fp = fopen(path, "rb");
  if (fp == NULL) {
    check(0, "uncertain_reference.tsv readable");
    return;
  }
  len = fread(text, 1, sizeof text - 1, fp);
  text[len] = '\0';
  (void)fclose(fp);
  for (line = text; line != NULL && *line != '\0'; line = save) {
    char *f[UREF_FIELDS];
    char *end = strchr(line, '\n');
    if (end != NULL) {
      *end = '\0';
    }
    save = end != NULL ? end + 1 : NULL;
    if (line[0] == '#' || strncmp(line, "function", 8) == 0 || line[0] == '\0') {
      continue;
    }
    if (uref_split(line, f) == UREF_FIELDS) {
      rows += uref_row(xll, f);
    }
  }
  check(rows >= UREF_MIN_ROWS, "the reference table checks at least 40 rows");
}

/* A refused call: both numbers are the error of the plain call, the note holds the reason. */
static void uref_errors(HMODULE xll) {
  const void *p = find_proc(xll, "ff_colebrook_u");
  const XLOPER12 *r;
  char note[TEXT_CAP];
  udf4_fn fn = NULL;
  if (p == NULL) {
    return;
  }
  memcpy((void *)&fn, (const void *)&p, sizeof fn);
  r = fn(1e5, 1e-4, 0.0, 0.0);
  check(uref_is_row(r) && r->val.array.lparray[1].xltype == xltypeNum &&
            r->val.array.lparray[1].val.num == 0.0,
        "exact inputs give std_dev 0");
  r = fn(1e5, 1e-4, -1.0, 0.0);
  check(uref_is_row(r) && r->val.array.lparray[0].xltype == xltypeErr, "negative std_dev is refused");
  if (uref_is_row(r)) {
    narrow(&r->val.array.lparray[2], note);
    check(strstr(note, "std_dev") != NULL, "the refusal names std_dev");
  }
  r = fn(-1.0, 1e-4, 0.0, 0.0);
  check(uref_is_row(r) && r->val.array.lparray[0].xltype == xltypeErr &&
            r->val.array.lparray[0].val.err == xlerrNum,
        "re = -1 gives #NUM! in the row");
}
