"""Generate the uncertainty inventory from public declarations and 50-digit formulas.

Run: python3 tools/oracle/gen_uncertainty_scope.py
No library code is called. Source: this repository's src/ and formulas.py.
"""

from __future__ import annotations

import re
from pathlib import Path
from typing import TYPE_CHECKING, Any, cast

import formulas as f
import mpmath as mp

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = Path(__file__).resolve().parents[2]
Dyn = Any  # mpmath numbers, matching the shared oracle typing convention
D = mp.mpf


def number(value: Dyn) -> str:
    """Format a computed value without implying binary floating-point accuracy."""
    return cast("str", mp.nstr(value, 14))


def colebrook(reynolds: Dyn, roughness: Dyn) -> Dyn:
    """Evaluate the independent closed form of the implicit equation."""
    c = mp.log(10) / 2
    x = c * reynolds / D("2.51")
    a = mp.log(10) * roughness * reynolds / D("18.574")
    w = mp.lambertw(x * mp.exp(a))
    return c * c / (a - w) ** 2


def formula(name: str, reynolds: Dyn, roughness: Dyn) -> Dyn:
    """Evaluate a method independently, with exact decimal formula constants."""
    if name in {"colebrook", "prandtl_von_karman_nikuradse"}:
        return colebrook(reynolds, D(0) if name != "colebrook" else roughness)
    return getattr(f, name)(f.MP, reynolds, roughness)


def seam(
    label: str, point: Dyn, left: Callable[[Dyn], Dyn], right: Callable[[Dyn], Dyn], unit: str
) -> str:
    """Compute branch values, derivatives, and the stated illustrative jump rule."""
    lv, rv = left(point), right(point)
    ls, rs = mp.diff(left, point), mp.diff(right, point)
    step = rv - lv
    sigma = D("0.01") * max(abs(lv), abs(rv))
    kind = "corner" if abs(step) <= D("0.01") * sigma else "jump"
    return (
        f"| {label} | {number(point)} | {number(step)} | {number(ls)} | "
        f"{number(rs)} | {number(sigma)} | {kind} | {unit} |"
    )


def rectangle(a: Dyn) -> Dyn:
    """Evaluate the finite rectangle sum and tail used by the source."""
    total = mp.fsum(mp.tanh(n * mp.pi / (2 * a)) / D(n) ** 5 for n in range(1, 256, 2))
    x = D(256)
    total += 1 / (8 * x**4) - 5 / (12 * x**6)
    return 96 / ((1 + a) ** 2 * (1 - 192 * a * total / mp.pi**5))


def annular_direct(k: Dyn) -> Dyn:
    """Evaluate the logarithmic annulus expression."""
    return 64 * (1 - k) ** 2 / (1 + k * k + (1 - k * k) / mp.log(k))


def annular_series(k: Dyn) -> Dyn:
    """Evaluate the source's forty-term annulus series."""
    q = (1 - k) / (1 + k)
    a = mp.fsum(q ** (2 * j) / (2 * j + 1) for j in range(40))
    b = mp.fsum(q ** (2 * j) * (1 / D(2 * j + 1) + 1 / D(2 * j + 3)) for j in range(40))
    return 128 * a / b


def inventory() -> list[tuple[str, str, str]]:
    """Read each exported module and helper trait, plus the C declarations."""
    rows = []
    lib = (ROOT / "src/lib.rs").read_text()
    for module in re.findall(r"^pub mod (\w+);", lib, re.MULTILINE):
        text = (ROOT / f"src/{module}.rs").read_text()
        rows.extend(
            (f"rust:{module}::{name}", module, name)
            for name in re.findall(r"^\s*pub (?:const )?fn (\w+)", text, re.MULTILINE)
        )
        for match in re.finditer(
            r"(?:re_ed_uncertain|one_real_uncertain)!\(\s*\w+\s*,\s*(\w+)\s*,\s*(\w+)",
            text,
        ):
            rows.extend((f"rust:{module}::{name}", module, name) for name in match.groups())
    text = (ROOT / "src/float.rs").read_text().split("pub trait Float:")[1].split("impl Float")[0]
    rows.extend(
        (f"rust:Float::{name}", "Float", name)
        for name in re.findall(r"^\s*fn (\w+)", text, re.MULTILINE)
    )
    header = (ROOT / "capi/include/ricemath_fluid_friction.h").read_text()
    rows.extend(
        (f"c:{name}", "C", name.removeprefix("rm_friction_").removesuffix("_f32"))
        for name in re.findall(r"^.*?\b(rm_friction_\w+)\([^;]+;", header, re.MULTILINE)
    )
    return sorted(rows)


def limits(name: str) -> str:
    """Describe the source checks and additional mathematical domain restrictions."""
    special = {
        "laminar": "finite re > 0; representable positive 64/re",
        "blasius": "finite re > 0; representable positive result",
        "prandtl_von_karman_nikuradse": "finite re > 0; positive finite Lambert result",
        "von_karman": "finite ed >= 0; ed=0 yields NoValue; ed != 3.7; positive finite result",
        "colebrook": "finite re > 0, 0 <= ed < 3.7; ed*re must not overflow",
        "wood_1966": "finite re > 0, ed > 0 (ed=0 gives NoValue)",
        "rao_kumar_2007": "finite re > 0, ed > 0; inverse log denominator nonzero",
        "darcy_weisbach": "finite fd,l,d,rho > 0, v >= 0; v=0 yields NoValue",
        "one_phase_dp": (
            "finite m,rho,mu,d,l > 0, roughness >= 0; derived re,ed and pressure must be valid"
        ),
        "rectangular_laminar_product": "finite aspect_ratio in [0,1]",
        "annular_laminar_product": "finite radius_ratio in [0,1)",
        "rectangular_hydraulic_diameter": "finite width,height > 0; positive representable result",
        "annular_hydraulic_diameter": "finite 0 <= inner_radius < outer_radius, outer_radius > 0",
    }
    return special.get(
        name,
        (
            "finite re > 0, ed >= 0; every log argument > 0, real power defined, "
            "divisors nonzero, final value finite and > 0"
        ),
    )


def seam_names(name: str) -> str:
    """Link source branches with the computed seam table or domain boundary notes."""
    return {
        "colebrook": "C1 ed=3.3; C2 a=W/2; L1 Lambert start l=1; adaptive iterations",
        "prandtl_von_karman_nikuradse": "L2 Lambert start l=1; adaptive iterations",
        "tsal_1989": "T1 A=0.018; Re or roughness can cross the same surface",
        "friction_factor": "D:Clamond Re=2040",
        "friction_factor_with": "D: every method at Re=2040; selected method's seams also apply",
        "one_phase_dp": "P1 derived Re=2040; default Clamond branch",
        "rectangular_laminar_product": "R1 aspect_ratio=0 endpoint",
        "annular_laminar_product": "A1 radius_ratio=0 endpoint; A2 q=1/2 (k=1/3)",
        "rectangular_hydraulic_diameter": "H1 width=height, min/max branch",
    }.get(name, "none inside the valid formula domain; domain edges below")


def whole_task_rows(lines: list[str]) -> list[str]:
    """Mark the rows of the whole-task record functions: no C form, each part has its own."""
    text = (
        "| out: not in scope for the C forms: the result is a record; each part has its own form "
        "for uncertain numbers | finite volume_flow,density,viscosity,diameter,length,gravity "
        "> 0, 0 <= roughness < diameter | P1 derived Re=2040; default Clamond branch |"
    )
    return [
        line.split("` |", 1)[0] + "` " + text if line.startswith("| `rust:whole_task::") else line
        for line in lines
    ]


def build() -> str:
    """Produce the complete source inventory and calculated seam report."""
    lines = [
        "# Uncertainty scope for plain calls",
        "",
        (
            "Existing calls keep their signatures and result bits. This table identifies"
            " where a later uncertainty API can use local slopes."
        ),
        "",
        "Generated with `python3 tools/oracle/gen_uncertainty_scope.py`, mpmath "
        + mp.__version__
        + (
            " at 50 decimal digits. Inputs and branches were read directly from the "
            "repository sources; no external paper was read."
        ),
        "",
        (
            "All numeric scalar functions are in scope, including exact arithmetic on "
            "real inputs. Integer, text, batch and trait helpers are out of scope. C "
            "scalar wrappers share the corresponding Rust limits and seams; status and "
            "metadata functions are helpers."
        ),
        "",
        "| public function | decision | input limits | seams |",
        "| --- | --- | --- | --- |",
    ]
    helpers = {
        "status_kind",
        "status_input",
        "status_name",
        "version",
        "method_count",
        "method_name",
        "laminar_transition_pipe",
    }
    for key, module, name in inventory():
        if module in {"Float", "batch", "uncertain"} or name in helpers | {"name"}:
            reason = (
                "batch/array or kernel helper"
                if module == "batch"
                else "trait, integer or text helper"
            )
            lines.append(f"| `{key}` | out: {reason} | — | — |")
        elif name.endswith(("_u", "_propagate")):
            base = name.removesuffix("_u").removesuffix("_propagate")
            lines.append(
                f"| `{key}` | out: uncertainty form of {base}, not a plain input | "
                f"{limits(base)} | {seam_names(base)} |"
            )
        else:
            lines.append(f"| `{key}` | in scope | {limits(name)} | {seam_names(name)} |")
    lines = whole_task_rows(lines)
    lines += [
        "",
        "## How to read seams",
        "",
        (
            "A step is right value minus left value. Slopes are partial derivatives with"
            " respect to the coordinate shown, holding the other inputs fixed. The table"
            " uses exact decimal formula constants and real arithmetic; it does not "
            "predict individual f32/f64 rounding steps. Algorithm-only switches use "
            "their common converged equation. Adaptive iteration stopping adds rounding-"
            "scale steps rather than a new physical regime."
        ),
        "",
        (
            "For illustration, the expected output std_dev is set to 1% of the larger "
            "branch value, printed per row. A step at most 1% of that std_dev is "
            "labelled corner by this policy, including smooth algorithm switches. A "
            "larger step is labelled jump. This is a stated example, not a promise about"
            " a caller's measurements; a different std_dev can change the label."
        ),
        "",
        (
            "| seam (source branch) | coordinate at seam | value step | left slope | "
            "right slope | typical output std_dev | result | coordinate / fixed inputs |"
        ),
        "| --- | ---: | ---: | ---: | ---: | ---: | --- | --- |",
    ]
    ed = D("0.0001")
    for method in re.findall(r'Self::\w+ => "(\w+)"', (ROOT / "src/dispatch.rs").read_text()):
        lines.append(
            seam(
                "D:" + method,
                D(2040),
                lambda r: 64 / r,
                lambda r, name=method: formula(name, r, ed),
                "Re; ed=0.0001",
            )
        )
    # Tsal seam, crossing in increasing roughness at a fixed Reynolds number.
    re_t = D("1e6")
    ed_t = (D("0.018") / D("0.11")) ** 4 - 68 / re_t
    lines.append(
        seam(
            "T1 tsal_1989",
            ed_t,
            lambda e: D("0.0028") + D("0.85") * D("0.11") * (68 / re_t + e) ** D("0.25"),
            lambda e: D("0.11") * (68 / re_t + e) ** D("0.25"),
            "ed; Re=1000000",
        )
    )
    re_c = D("1e5")
    lines.append(
        seam(
            "C1 colebrook",
            D("3.3"),
            lambda e: colebrook(re_c, e),
            lambda e: colebrook(re_c, e),
            "ed; Re=100000",
        )
    )
    # a=W/2 implies a=ln(x/(2a)); solve a*exp(a)=x/2.
    x = mp.log(10) / 2 * re_c / D("2.51")
    ed_c = mp.lambertw(x / 2) * D("18.574") / (mp.log(10) * re_c)
    lines.append(
        seam(
            "C2 colebrook",
            ed_c,
            lambda e: colebrook(re_c, e),
            lambda e: colebrook(re_c, e),
            "ed; Re=100000; a=W/2",
        )
    )
    for label, roughness in (("L1 colebrook", ed), ("L2 smooth-pipe", D(0))):
        re_l = mp.findroot(
            lambda r, e=roughness: (
                mp.log(mp.log(10) / 2 * r / D("2.51")) + mp.log(10) * e * r / D("18.574") - 1
            ),
            (D(5), D(7)),
        )
        lines.append(
            seam(
                label,
                re_l,
                lambda r, e=roughness: colebrook(r, e),
                lambda r, e=roughness: colebrook(r, e),
                "Re; ed=" + str(roughness),
            )
        )
    lines.extend(
        (
            seam(
                "A2 annular_laminar_product",
                D(1) / 3,
                annular_direct,
                annular_series,
                "radius_ratio",
            ),
            seam(
                "H1 rectangular_hydraulic_diameter",
                D(1),
                lambda w: 2 * w / (1 + w),
                lambda w: 2 / (1 + 1 / w),
                "width (m); height=1 m",
            ),
        )
    )
    # Pressure follows the dispatch seam on a mass-flow coordinate.
    rho, mu, diameter, length = D(1000), D("0.001"), D("0.1"), D(1)
    mass = D(2040) * mp.pi * diameter * mu / 4

    def scale(m: Dyn) -> Dyn:
        """Return pressure per friction factor at fixed pipe conditions."""
        return length / diameter * rho * (4 * m / (mp.pi * diameter**2 * rho)) ** 2 / 2

    def reynolds(m: Dyn) -> Dyn:
        """Return Reynolds number along the mass-flow coordinate."""
        return 4 * m / (mp.pi * diameter * mu)

    lines.append(
        seam(
            "P1 one_phase_dp",
            mass,
            lambda m: scale(m) * 64 / reynolds(m),
            lambda m: scale(m) * f.clamond(f.MP, reynolds(m), ed),
            "m (kg/s); rho=1000, mu=0.001, d=0.1, roughness=0.00001, l=1",
        )
    )
    lines += [
        "",
        "## Domain endpoints and numerical limits",
        "",
        (
            "All inputs must be finite. Invalid inputs return errors; there is no "
            "numeric value or slope on the rejected side. Thus an error boundary has no "
            "two-sided numeric step and receives no corner/jump label. Every positive-"
            "result function also rejects zero, negative, infinite or NaN results. "
            "Overflow and underflow boundaries depend on f32/f64 and intermediate "
            "operation order; uncertainty support must propagate these errors, rather "
            "than use a derivative across them."
        ),
        "",
        (
            "R1: rectangular_laminar_product at aspect_ratio=0 has value 96 and right "
            "slope computed below; the left side is outside the domain. Its finite sum "
            "approaches that same value, so the endpoint step is zero. At aspect_ratio=1"
            " only the left derivative exists. A1: annular_laminar_product at "
            "radius_ratio=0 has value 64 and infinite positive right slope; the left "
            "side is invalid. At radius_ratio=1 the limiting value is 96, but the "
            "endpoint is rejected. No clamp or material lookup table is present in these"
            " scalar modules."
        ),
        "",
        "| endpoint | value | allowed-side slope |",
        "| --- | ---: | ---: |",
        "| rectangle a=0 | 96 | "
        + number(
            96
            * (
                -2
                + 192
                / mp.pi**5
                * (
                    mp.fsum(1 / D(n) ** 5 for n in range(1, 256, 2))
                    + 1 / (8 * D(256) ** 4)
                    - 5 / (12 * D(256) ** 6)
                )
            )
        )
        + " |",
        "| rectangle a=1 | "
        + number(rectangle(D(1)))
        + " | "
        + number(mp.diff(rectangle, D(1)))
        + " |",
        "| annulus k=0 | 64 | +infinity |",
        "| annulus k approaches 1 | 96 (limit only) | 0 (limit) |",
        "",
        (
            "The formula domain also excludes logarithm arguments at or below zero, zero"
            " divisors and non-real fractional powers. These are singular/error "
            "surfaces, not hidden regime seams. Turbulent correlation applicability "
            "bands in the existing API documentation are advisory and do not select a "
            "branch. laminar and blasius have no internal seams; churchill_1977 blends "
            "its terms continuously without a regime switch. one_phase_dp inherits the "
            "default dispatcher seam, and friction_factor_with additionally inherits the"
            " chosen formula's seams. The ed=0 boundary is one-sided even for methods "
            "that accept it; no negative roughness is evaluated."
        ),
        "",
        "## Release notes",
        "",
        "This inventory prepares uncertainty support; plain scalar behavior is unchanged.",
        "",
        "## Technical notes",
        "",
        (
            "Source locators: src/dispatch.rs (Re=2040), src/explicit_1984_2002.rs "
            "(Tsal), src/colebrook.rs (ed=3.3 and denominator selection), src/lambert.rs"
            " (start and iteration stopping), src/duct_laminar.rs (duct branches), "
            "src/pressure.rs (derived flow). Read: direct. Exact equations and decimal "
            "constants come from these sources and tools/oracle/formulas.py. Rebuild the"
            " report rather than editing numeric cells."
        ),
        "",
    ]
    reference = (ROOT / "docs/pages/functions.md").read_text()
    language_line = next(
        line for line in reference.splitlines() if line.startswith("**Languages:**")
    )
    lines.insert(2, language_line + "\n")
    # Use the canonical descriptions and footer so the website keeps its page standard.
    descriptions = []
    for section in re.split(r"^### ", reference, flags=re.MULTILINE)[1:]:
        heading = section.splitlines()[0]
        plain = next(
            (line for line in section.splitlines() if line.startswith("**In plain words:**")), None
        )
        if plain:
            descriptions.extend(["### " + heading, "", plain, ""])
    position = lines.index("## Release notes")
    lines[position:position] = ["## Plain call reference", "", *descriptions]
    lines.append(reference[reference.rfind("\n---\n") :].strip() + "\n")
    return "\n".join(lines)


if __name__ == "__main__":
    with mp.workdps(50):
        (ROOT / "docs/uncertainty-scope.md").write_text(build())
