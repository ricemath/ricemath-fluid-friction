"""Unit tests for the header reader of tools/check_c_exports.py (standard library only).

Run: python3 -I tools/test_check_c_exports.py
"""

import importlib
import sys
import tempfile
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parent
REPO = TOOLS.parent
sys.path.insert(0, str(TOOLS))

cce = importlib.import_module("check_c_exports")

HEADERS = [
    REPO / "capi" / "include" / "ricemath_fluid_friction.h",
    REPO / "capi" / "include" / "ricemath_fluid_friction_uncertain.h",
]


class DeclaredNamesTest(unittest.TestCase):
    """The header reader takes only file-level rm_ declarations."""

    def test_name_in_comment_is_not_a_declaration(self) -> None:
        """One header-reader or check case."""
        text = (
            "/* int32_t rm_hidden(double x); */\n// rm_also_hidden(\nint32_t rm_shown(double x);\n"
        )
        assert cce.declared_names(text) == {"rm_shown"}

    def test_callback_parameter_is_not_a_declaration(self) -> None:
        """One header-reader or check case."""
        text = "int32_t rm_run(int32_t (*rm_cb)(double), double x);\n"
        assert cce.declared_names(text) == {"rm_run"}

    def test_declaration_across_three_lines(self) -> None:
        """One header-reader or check case."""
        text = "int32_t\nrm_split_across(\n    double re,\n    double *out);\n"
        assert cce.declared_names(text) == {"rm_split_across"}

    def test_macro_is_not_a_declaration(self) -> None:
        """One header-reader or check case."""
        text = (
            "#define rm_macro(x) ((x) + 1)\n"
            "#define RM_MULTI(a) \\\n    rm_multi_line(a)\n"
            "int32_t rm_real(void);\n"
        )
        assert cce.declared_names(text) == {"rm_real"}

    def test_typedef_and_struct_field_are_not_declarations(self) -> None:
        """One header-reader or check case."""
        text = (
            "typedef int32_t (*rm_fn_t)(double);\n"
            "typedef struct { int32_t (*rm_field)(double); } rm_box;\n"
            "int32_t rm_kept(void);\n"
        )
        assert cce.declared_names(text) == {"rm_kept"}

    def test_static_inline_function_is_not_a_declaration(self) -> None:
        """One header-reader or check case."""
        text = (
            "static inline int32_t rm_inline_helper(double x) { return (int32_t)x; }\n"
            "int32_t rm_api(void);\n"
        )
        assert cce.declared_names(text) == {"rm_api"}

    def test_extern_c_block_contents_are_file_level(self) -> None:
        """One header-reader or check case."""
        text = 'extern "C" {\nint32_t rm_in_block(void);\n}\n'
        assert cce.declared_names(text) == {"rm_in_block"}

    def test_non_rm_names_are_ignored(self) -> None:
        """One header-reader or check case."""
        text = "int32_t helper(void);\nint32_t rm_only(void);\n"
        assert cce.declared_names(text) == {"rm_only"}


class MainTest(unittest.TestCase):
    """A header copy with one declaration removed makes the check exit 1."""

    def test_removed_declaration_makes_check_fail(self) -> None:
        """One header-reader or check case."""
        lib = REPO / "target" / "release" / "libricemath_fluid_friction_capi.a"
        if not lib.exists():
            self.skipTest("release library not built")
        lines = HEADERS[0].read_text(encoding="utf-8").splitlines(keepends=True)
        kept = [line for line in lines if "rm_friction_colebrook(double re" not in line]
        assert len(kept) == len(lines) - 1
        with tempfile.TemporaryDirectory() as tmp:
            copy = Path(tmp) / "ricemath_fluid_friction.h"
            copy.write_text("".join(kept), encoding="utf-8")
            code = cce.main(["check_c_exports.py", str(lib), str(copy), str(HEADERS[1])])
        assert code == 1


if __name__ == "__main__":
    unittest.main()
