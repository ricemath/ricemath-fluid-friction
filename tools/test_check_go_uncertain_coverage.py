"""Tests for tools/check_go_uncertain_coverage.py (standard library only).

Each test is one Given / When / Then case on temporary directories; none needs the real go/.
Run: python3 -I tools/test_check_go_uncertain_coverage.py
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

chk = importlib.import_module("check_go_uncertain_coverage")

HEADER = (
    "int32_t rm_friction_foo_2011_1_u(const rm_measured *a, rm_measured_out *o);\n"
    "int32_t rm_friction_foo_2011_1_f32_u(const rm_measured_f32 *a, rm_out_f32 *p);\n"
    "int32_t rm_friction_foo_2011_1_propagate(const double *x);\n"
    "int32_t rm_friction_foo_2011_1_propagate_f32(const float *x);\n"
)
GO_FULL = (
    "package x\n\nvar (\n\tFoo2011OneU = u2(fooP)\n"
    "\tFoo2011OnePropagate = propagate(fooP)\n)\n"
)


def run(header: str, go_src: str) -> tuple[int, str]:
    """Run the checker on temporary directories; return the exit code and the output."""
    with tempfile.TemporaryDirectory() as tmp:
        c_dir, go_dir = Path(tmp) / "c", Path(tmp) / "go"
        c_dir.mkdir()
        go_dir.mkdir()
        (c_dir / "h.h").write_text(header, encoding="utf-8")
        (go_dir / "f.go").write_text(go_src, encoding="utf-8")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = chk.main(["x", str(c_dir), str(go_dir)])
    return code, out.getvalue()


class CoverageTest(unittest.TestCase):
    """The checker compares C forms with Go forms."""

    def test_missing_function_is_reported_once(self) -> None:
        """Missing function is reported once, with the f32 form counted with the f64 form."""
        code, out = run(HEADER, "package x\n")
        assert code == 1
        assert out.splitlines() == ["foo_2011_1"]

    def test_full_coverage_passes(self) -> None:
        """Full coverage passes and prints no name."""
        code, out = run(HEADER, GO_FULL)
        assert code == 0
        assert out == ""

    def test_one_form_only_is_missing(self) -> None:
        """A Go U form without a Propagate form is still missing."""
        go = "package x\n\nvar Foo2011OneU = u2(fooP)\n"
        code, out = run(HEADER, go)
        assert code == 1
        assert out.splitlines() == ["foo_2011_1"]

    def test_names_print_in_byte_order(self) -> None:
        """Names are sorted by bytes, one on each line."""
        header = HEADER + "int32_t rm_friction_bar_u(void);\nint32_t rm_friction_Zed_u(void);\n"
        code, out = run(header, "package x\n")
        assert code == 1
        assert out.splitlines() == ["bar", "foo_2011_1"]

    def test_entry_without_reason_fails(self) -> None:
        """Entry without a reason fails and is named."""
        saved = dict(chk.EXEMPT)
        chk.EXEMPT["foo_2011_1"] = "  "
        try:
            code, out = run(HEADER, GO_FULL)
        finally:
            chk.EXEMPT.clear()
            chk.EXEMPT.update(saved)
        assert code == 1
        assert "foo_2011_1" in out

    def test_entry_with_reason_hides_function(self) -> None:
        """A listed function with a reason is not reported."""
        saved = dict(chk.EXEMPT)
        chk.EXEMPT["foo_2011_1"] = "takes a callback that Go cannot express"
        try:
            code, out = run(HEADER, "package x\n")
        finally:
            chk.EXEMPT.clear()
            chk.EXEMPT.update(saved)
        assert code == 0
        assert out == ""

    def test_shipped_list_has_reasons(self) -> None:
        """Each shipped entry has a reason."""
        assert all(r.strip() for r in chk.EXEMPT.values())


if __name__ == "__main__":
    unittest.main()
