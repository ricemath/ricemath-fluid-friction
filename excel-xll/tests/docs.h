/* Document check, included by harness.c: the example output and the ids of docs/excel-xll.md
 * must equal what the exported UDFs give. The default path is relative to the gate's folder. */
#define DOC_PATH "docs/excel-xll.md"
#define DOC_MARKER "<!-- expected output of the XLL harness example -->"
#define DOC_LINES 7
#define DOC_CAP 131072

static void doc_cell(char *out, size_t cap, const char *formula, const XLOPER12 *r) {
  if (r->xltype == xltypeNum) {
    (void)snprintf(out, cap, "%s -> %.12g", formula, r->val.num);
  } else if (r->xltype == xltypeErr && r->val.err == xlerrNum) {
    (void)snprintf(out, cap, "%s -> #NUM!", formula);
  } else {
    (void)snprintf(out, cap, "%s -> unexpected result", formula);
  }
}

typedef XLOPER12 *(__stdcall *doc_udf1_fn)(double);

/* Builds the example lines through the exported UDFs. */
static void doc_example(HMODULE xll, char lines[DOC_LINES][TEXT_CAP]) {
  static const char *const procs[] = {"ff_friction_factor", "ff_colebrook", "ff_haaland"};
  static const char *const formulas[] = {"=FLUIDFRICTION.FRICTION_FACTOR(A2,B2)",
                                         "=FLUIDFRICTION.COLEBROOK(A2,B2)",
                                         "=FLUIDFRICTION.HAALAND(A2,B2)"};
  (void)snprintf(lines[0], TEXT_CAP, "Re = %.12g, e/D = %.12g", 1e5, 1e-4);
  for (size_t i = 0; i < 3; i++) {
    const void *p = find_proc(xll, procs[i]);
    udf2_fn fn = NULL;
    if (p == NULL) {
      return;
    }
    memcpy((void *)&fn, (const void *)&p, sizeof fn);
    doc_cell(lines[i + 1], TEXT_CAP, formulas[i], fn(1e5, 1e-4));
  }
  {
    const void *p = find_proc(xll, "ff_colebrook");
    udf2_fn fn = NULL;
    if (p != NULL) {
      memcpy((void *)&fn, (const void *)&p, sizeof fn);
      doc_cell(lines[4], TEXT_CAP, "=FLUIDFRICTION.COLEBROOK(-1,0)", fn(-1.0, 0.0));
    }
  }
  {
    const void *p = find_proc(xll, "ff_rectangular_laminar_product");
    const void *q = find_proc(xll, "ff_rectangular_laminar_product_u");
    doc_udf1_fn f1 = NULL;
    udf2_fn f2 = NULL;
    if (p != NULL && q != NULL) {
      const XLOPER12 *r;
      memcpy((void *)&f1, (const void *)&p, sizeof f1);
      memcpy((void *)&f2, (const void *)&q, sizeof f2);
      doc_cell(lines[5], TEXT_CAP, "=FLUIDFRICTION.RECTANGULAR_LAMINAR_PRODUCT(A3)", f1(0.5));
      r = f2(0.5, 0.01);
      if (r->xltype == xltypeMulti && r->val.array.lparray[0].xltype == xltypeNum &&
          r->val.array.lparray[1].xltype == xltypeNum) {
        (void)snprintf(lines[6], TEXT_CAP,
                       "=FLUIDFRICTION.RECTANGULAR_LAMINAR_PRODUCT_U(A3,B3) -> %.12g, %.12g",
                       r->val.array.lparray[0].val.num, r->val.array.lparray[1].val.num);
      } else {
        (void)snprintf(lines[6], TEXT_CAP, "unexpected result");
      }
    }
  }
}

/* Compares the example lines with the text block after the marker line. */
static void doc_compare(const char *doc, const char *lines) {
  const char *p = strstr(doc, DOC_MARKER);
  char what[2 * TEXT_CAP];
  if (p != NULL) {
    p = strstr(p, "```text\n");
  }
  if (p == NULL) {
    check(0, "document has the marker line and a text block");
    return;
  }
  p += strlen("```text\n");
  for (int i = 0; i < DOC_LINES; i++) {
    size_t n = strcspn(p, "\n");
    if (strlen(lines + (size_t)i * TEXT_CAP) != n || strncmp(p, lines + (size_t)i * TEXT_CAP, n) != 0) {
      (void)snprintf(what, sizeof what, "document example line %d differs; expected: %s", i + 1,
                     lines + (size_t)i * TEXT_CAP);
      check(0, what);
      return;
    }
    p += n + (p[n] == '\n' ? 1 : 0);
  }
  check(strncmp(p, "```", 3) == 0, "document example block has no extra line");
}

static void doc_run(HMODULE xll, const char *path) {
  static char doc[DOC_CAP];
  char lines[DOC_LINES][TEXT_CAP] = {{0}};
  char what[2 * TEXT_CAP];
  FILE *fp = fopen(path, "rb");
  size_t len;
  if (fp == NULL) {
    check(0, "docs/excel-xll.md readable");
    return;
  }
  len = fread(doc, 1, sizeof doc - 1, fp);
  doc[len] = '\0';
  (void)fclose(fp);
  for (size_t i = 0; i < UDF_ROW_COUNT; i++) {
    (void)snprintf(what, sizeof what, "`%s`", udf_rows[i].id);
    (void)snprintf(what + TEXT_CAP, TEXT_CAP, "document names id %s", udf_rows[i].id);
    check(strstr(doc, what) != NULL, what + TEXT_CAP);
    (void)snprintf(what, sizeof what, "`%s`", udf_rows[i].proc);
    (void)snprintf(what + TEXT_CAP, TEXT_CAP, "document names procedure %s", udf_rows[i].proc);
    check(strstr(doc, what) != NULL, what + TEXT_CAP);
  }
  doc_example(xll, lines);
  for (int i = 0; i < DOC_LINES; i++) {
    (void)printf("%s\n", lines[i]);
  }
  doc_compare(doc, &lines[0][0]);
}
