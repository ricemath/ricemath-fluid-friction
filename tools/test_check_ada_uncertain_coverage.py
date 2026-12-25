"""Tests for tools/check_ada_uncertain_coverage.py (standard library only).

Each test is one Given / When / Then case. Run: python3 -I tools/test_check_ada_uncertain_coverage.py
"""

import contextlib
import importlib
import io
import sys
import tempfile
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))

chk = importlib.import_module("check_ada_uncertain_coverage")

HEADER = (
    "int32_t rm_friction_foo_2011_1_u(rm_measured a, rm_measured_out *o);\n"
    "int32_t rm_friction_foo_2011_1_f32_u(rm_measured_f32 a, rm_measured_out_f32 *p);\n"
    "int32_t rm_friction_foo_2011_1_propagate(const double *x);\n"
    "int32_t rm_friction_foo_2011_1_propagate_f32(const float *x);\n"
)
ADA_FULL = "package P is\n   function Foo_2011_1 (A : Measured) return Outcome;\nend P;\n"


def run(header: str, ada_src: str) -> tuple[int, str]:
    """Run the checker on temporary directories; return the exit code and the output."""
    with tempfile.TemporaryDirectory() as tmp:
        c_dir, ada_dir = Path(tmp) / "c", Path(tmp) / "ada"
        c_dir.mkdir()
        ada_dir.mkdir()
        (c_dir / "h.h").write_text(header, encoding="utf-8")
        (ada_dir / "x-generic_uncertain.ads").write_text(ada_src, encoding="utf-8")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = chk.main(["x", str(c_dir), str(ada_dir)])
    return code, out.getvalue()


class CoverageTest(unittest.TestCase):
    """The checker compares C forms with Ada forms."""

    def test_missing_function_is_reported_once(self) -> None:
        """Missing function is reported once; the f32 form counts with the f64 form."""
        code, out = run(HEADER, "package P is\nend P;\n")
        assert code == 1
        assert out.splitlines() == ["foo_2011_1"]

    def test_full_coverage_passes(self) -> None:
        """Full coverage passes and prints no name."""
        code, out = run(HEADER, ADA_FULL)
        assert code == 0
        assert out == ""

    def test_real_tree_is_covered(self) -> None:
        """The real C header and ada/src have no missing form."""
        code, out = run_real()
        assert (code, out) == (0, "")

    def test_one_form_removed_from_copy_of_real_names_fails(self) -> None:
        """Remove one form from a copy of the real ada/ names: the check fails and names it."""
        with tempfile.TemporaryDirectory() as tmp:
            copy = Path(tmp) / "src"
            copy.mkdir()
            for spec in (chk.ROOT / "ada" / "src").glob("*generic_uncertain*.ads"):
                text = spec.read_text(encoding="utf-8")
                text = text.replace("function Blasius ", "function Removed_Blasius ")
                (copy / spec.name).write_text(text, encoding="utf-8")
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                code = chk.main(["x", str(chk.ROOT / "capi" / "include"), str(copy)])
        assert code == 1
        assert out.getvalue().splitlines() == ["blasius"]

    def test_exempt_entries_have_a_real_reason(self) -> None:
        """Every entry of EXEMPT has a reason, and none says "not written yet"."""
        assert chk.bad_reasons() == []
        saved = dict(chk.EXEMPT)
        try:
            chk.EXEMPT["foo_2011_1"] = "Not written yet"
            assert chk.bad_reasons() == ["foo_2011_1"]
            chk.EXEMPT["foo_2011_1"] = ""
            assert chk.bad_reasons() == ["foo_2011_1"]
        finally:
            chk.EXEMPT.clear()
            chk.EXEMPT.update(saved)

    def test_exempt_entry_with_reason_passes(self) -> None:
        """A function with a real reason in EXEMPT is not reported."""
        chk.EXEMPT["foo_2011_1"] = "output is a table, not a number"
        try:
            code, out = run(HEADER, "package P is\nend P;\n")
        finally:
            chk.EXEMPT.pop("foo_2011_1")
        assert (code, out) == (0, "")


def run_real() -> tuple[int, str]:
    """Run the checker on the real tree."""
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        code = chk.main(["x"])
    return code, out.getvalue()


if __name__ == "__main__":
    unittest.main()
