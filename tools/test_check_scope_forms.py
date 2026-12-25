"""Self-test of tools/check_scope_forms.py (standard library only)."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_scope_forms as c

PAGE = "| `c:rm_friction_foo` | in scope | x | none |\n| `c:rm_friction_bar` | out | x | none |\n"
NAMES = c.scope_names(PAGE)
assert NAMES == ["rm_friction_foo"], NAMES
assert c.missing(NAMES, "int32_t rm_friction_foo_u(rm_measured a);") == []
assert c.missing(NAMES, "int32_t rm_friction_foo_propagate(const double *x);") == []
HDR32 = "int32_t rm_friction_foo_propagate_f32(const float *x);"
assert c.missing(["rm_friction_foo_f32"], HDR32) == []
assert c.missing(NAMES, "int32_t rm_friction_other_u(x);") == ["rm_friction_foo"]
print("check_scope_forms self-test ok")
