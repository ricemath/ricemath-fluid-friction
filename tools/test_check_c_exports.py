#!/usr/bin/env python3
"""Unit tests for the header reader of tools/check_c_exports.py (standard library only).

Run: python3 -I tools/test_check_c_exports.py
"""

import os
import shutil
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import check_c_exports as cce  # noqa: E402

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HEADERS = [
    os.path.join(REPO, "capi", "include", "ricemath_fluid_friction.h"),
    os.path.join(REPO, "capi", "include", "ricemath_fluid_friction_uncertain.h"),
]


class DeclaredNamesTest(unittest.TestCase):
    def test_name_in_comment_is_not_a_declaration(self):
        text = "/* int32_t rm_hidden(double x); */\n// rm_also_hidden(\nint32_t rm_shown(double x);\n"
        self.assertEqual(cce.declared_names(text), {"rm_shown"})

    def test_callback_parameter_is_not_a_declaration(self):
        text = "int32_t rm_run(int32_t (*rm_cb)(double), double x);\n"
        self.assertEqual(cce.declared_names(text), {"rm_run"})

    def test_declaration_across_three_lines(self):
        text = "int32_t\nrm_split_across(\n    double re,\n    double *out);\n"
        self.assertEqual(cce.declared_names(text), {"rm_split_across"})

    def test_macro_is_not_a_declaration(self):
        text = "#define rm_macro(x) ((x) + 1)\n#define RM_MULTI(a) \\\n    rm_multi_line(a)\nint32_t rm_real(void);\n"
        self.assertEqual(cce.declared_names(text), {"rm_real"})

    def test_typedef_and_struct_field_are_not_declarations(self):
        text = (
            "typedef int32_t (*rm_fn_t)(double);\n"
            "typedef struct { int32_t (*rm_field)(double); } rm_box;\n"
            "int32_t rm_kept(void);\n"
        )
        self.assertEqual(cce.declared_names(text), {"rm_kept"})

    def test_static_inline_function_is_not_a_declaration(self):
        text = "static inline int32_t rm_inline_helper(double x) { return (int32_t)x; }\nint32_t rm_api(void);\n"
        self.assertEqual(cce.declared_names(text), {"rm_api"})

    def test_extern_c_block_contents_are_file_level(self):
        text = 'extern "C" {\nint32_t rm_in_block(void);\n}\n'
        self.assertEqual(cce.declared_names(text), {"rm_in_block"})

    def test_non_rm_names_are_ignored(self):
        text = "int32_t helper(void);\nint32_t rm_only(void);\n"
        self.assertEqual(cce.declared_names(text), {"rm_only"})


class MainTest(unittest.TestCase):
    def test_removed_declaration_makes_check_fail(self):
        tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, tmp)
        copy = os.path.join(tmp, "ricemath_fluid_friction.h")
        with open(HEADERS[0], encoding="utf-8") as handle:
            lines = handle.readlines()
        kept = [line for line in lines if "rm_friction_colebrook(double re" not in line]
        self.assertEqual(len(kept), len(lines) - 1)
        with open(copy, "w", encoding="utf-8") as handle:
            handle.writelines(kept)
        lib = os.path.join(REPO, "target", "release", "libricemath_fluid_friction_capi.a")
        if not os.path.exists(lib):
            self.skipTest("release library not built")
        self.assertEqual(cce.main(["check_c_exports.py", lib, copy, HEADERS[1]]), 1)


if __name__ == "__main__":
    unittest.main()
