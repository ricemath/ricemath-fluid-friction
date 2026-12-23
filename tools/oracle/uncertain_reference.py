"""Reference derivatives for the uncertain forms (part 1), at 50 digits with mpmath.

The formulas are written here from the spec files and the plain formulas, not from the Rust
derivatives. mpmath differentiates each formula (mp.diff, a numerical differentiation at 50
digits with a step that leaves 30 or more correct digits); the Colebrook equation is solved
with findroot and differentiated by the implicit derivative with mp.diff of the residual.

Usage: python3 tools/oracle/uncertain_reference.py > tests/data/uncertain_reference.tsv
Columns: function, x1, x2, value, d_x1, d_x2 (x2, d_x2 are `-` for a function of one input).
"""

from collections.abc import Callable
from typing import Any, TypeAlias

import mpmath
from mpmath import cbrt, diff, findroot, inf, log, log10, mp, mpf, nsum, pi, tanh

Mpf: TypeAlias = Any
Fn2: TypeAlias = Callable[[Any, Any], Any]

mp.dps = 50

RE_ED_POINTS = [(1e5, 1e-4), (4e3, 1e-2), (1e7, 1e-6), (3e4, 0.05), (2e6, 0.0)]


def moody(re: Mpf, ed: Mpf) -> Mpf:
    """Return the formula of moody from the spec."""
    return mpf("0.0055") * (1 + cbrt(20000 * ed + mpf(10) ** 6 / re))


def alshul(re: Mpf, ed: Mpf) -> Mpf:
    """Return the formula of alshul from the spec."""
    return mpf("0.11") * (68 / re + ed) ** mpf("0.25")


def wood(re: Mpf, ed: Mpf) -> Mpf:
    """Return the formula of wood from the spec."""
    a = mpf("1.62") * ed ** mpf("0.134")
    return mpf("0.094") * ed ** mpf("0.225") + mpf("0.53") * ed + 88 * ed ** mpf("0.4") * re ** (-a)


def churchill_1973(re: Mpf, ed: Mpf) -> Mpf:
    """Return the formula of churchill_1973 from the spec."""
    lg = log10(ed / mpf("3.7") + (7 / re) ** mpf("0.9"))
    return mpf("0.25") / lg**2


def eck(re: Mpf, ed: Mpf) -> Mpf:
    """Return the formula of eck from the spec."""
    lg = log10(ed / mpf("3.715") + 15 / re)
    return mpf("0.25") / lg**2


def jain(re: Mpf, ed: Mpf) -> Mpf:
    """Return the formula of jain from the spec."""
    t = mpf("2.28") - 4 * log10(ed + (mpf("29.843") / re) ** mpf("0.9"))
    return 4 / t**2


def swamee_jain(re: Mpf, ed: Mpf) -> Mpf:
    """Return the formula of swamee_jain from the spec."""
    t = -4 * log10((mpf("6.97") / re) ** mpf("0.9") + ed / mpf("3.7"))
    return 4 / t**2


def churchill_1977(re: Mpf, ed: Mpf) -> Mpf:
    """Return the formula of churchill_1977 from the spec."""
    a2 = (mpf("2.457") * log((7 / re) ** mpf("0.9") + mpf("0.27") * ed)) ** 16
    a3 = (mpf(37530) / re) ** 16
    return 8 * ((8 / re) ** 12 + (a2 + a3) ** mpf("-1.5")) ** (mpf(1) / 12)


def chen(re: Mpf, ed: Mpf) -> Mpf:
    """Return the formula of chen from the spec."""
    a4 = ed ** mpf("1.1098") / mpf("2.8257") + (mpf("7.149") / re) ** mpf("0.8981")
    t = -4 * log10(ed / mpf("3.7065") - mpf("5.0452") / re * log10(a4))
    return 4 / t**2


def colebrook(re: Mpf, ed: Mpf) -> tuple[Mpf, Mpf, Mpf]:
    """Value and both implicit derivatives of the Colebrook equation."""

    # 1/sqrt(f) = -2 log10(ed/3.7 + 2.51/(re sqrt(f))); solve for x = 1/sqrt(f).
    def residual(x: Mpf, re_: Mpf, ed_: Mpf) -> Mpf:
        return x + 2 * log10(ed_ / mpf("3.7") + mpf("2.51") * x / re_)

    x0 = findroot(lambda x: residual(x, re, ed), mpf(6))
    f = 1 / x0**2
    fx = diff(lambda x: residual(x, re, ed), x0)
    fre = diff(lambda r: residual(x0, r, ed), re)
    fed = diff(lambda e: residual(x0, re, e), ed)
    dfdx = -2 / x0**3
    return f, dfdx * (-fre / fx), dfdx * (-fed / fx)


def rectangular_hydraulic_diameter(w: Mpf, h: Mpf) -> Mpf:
    """Return the formula of rectangular_hydraulic_diameter from the spec."""
    return 2 * w * h / (w + h)


def annular_hydraulic_diameter(ri: Mpf, ro: Mpf) -> Mpf:
    """Return the formula of annular_hydraulic_diameter from the spec."""
    return 2 * (ro - ri)


def rectangular_laminar_product(a: Mpf) -> Mpf:
    """Return the formula of rectangular_laminar_product from the spec."""
    s = nsum(lambda j: tanh((2 * j + 1) * pi / (2 * a)) / (2 * j + 1) ** 5, [0, inf])
    return 96 / ((1 + a) ** 2 * (1 - 192 * a * s / pi**5))


def annular_laminar_product(k: Mpf) -> Mpf:
    """Return the formula of annular_laminar_product from the spec."""
    return 64 * (1 - k) ** 2 / (1 + k**2 + (1 - k**2) / log(k))


def brkic_beta(re: Mpf) -> Mpf:
    """Return the shared term beta of the two formulas of Brkic (2011)."""
    return log(re / (mpf("1.816") * log(mpf("1.1") * re / log(1 + mpf("1.1") * re))))


def papaevangelo(re: Mpf, ed: Mpf) -> Mpf:
    """Return the formula of papaevangelo_2010 from the spec."""
    q = 7 - log10(re)
    a = log10(ed / mpf("3.615") + mpf("7.366") / re ** mpf("0.9142"))
    return (mpf("0.2479") - mpf("0.0000947") * q**4) / a**2


def brkic_1(re: Mpf, ed: Mpf) -> Mpf:
    """Return the formula of brkic_2011_1 from the spec."""
    a = -2 * log10(mpf(10) ** (-mpf("0.4343") * brkic_beta(re)) + ed / mpf("3.71"))
    return 1 / a**2


def brkic_2(re: Mpf, ed: Mpf) -> Mpf:
    """Return the formula of brkic_2011_2 from the spec."""
    a = -2 * log10(mpf("2.18") * brkic_beta(re) / re + ed / mpf("3.71"))
    return 1 / a**2


def fang(re: Mpf, ed: Mpf) -> Mpf:
    """Return the formula of fang_2011 from the spec."""
    a = log(
        mpf("0.234") * ed ** mpf("1.1007")
        - mpf("60.525") / re ** mpf("1.1105")
        + mpf("56.291") / re ** mpf("1.0712")
    )
    return mpf("1.613") / a**2


def avci(re: Mpf, ed: Mpf) -> Mpf:
    """Return the formula of avci_karagoz_2009 from the spec."""
    rough = 1 + mpf("0.01") * re * ed * (1 + 10 * mp.sqrt(ed))
    return mpf("6.4") / (log(re) - log(rough)) ** mpf("2.4")


def laminar_f(re: Mpf) -> Mpf:
    """Return the laminar friction factor."""
    return 64 / re


def blasius_f(re: Mpf) -> Mpf:
    """Return the formula of blasius from the spec."""
    return mpf("0.3164") * re ** mpf("-0.25")


def von_karman_f(ed: Mpf) -> Mpf:
    """Return the formula of von_karman from the spec."""
    return 1 / (-2 * log10(ed / mpf("3.7"))) ** 2


def pkn_f(re: Mpf) -> Mpf:
    """Return the smooth-pipe value from 1/sqrt(f) = (2/ln 10) ln(Re / (2.51 sqrt(f)))."""
    x = findroot(lambda t: t - 2 / log(10) * log(re / t / mpf("2.51")), mpf(6), tol=mpf(10) ** -45)
    return 1 / x**2


def fmt(x: Mpf) -> str:
    """Format a number with 25 digits."""
    return str(mp.nstr(x, 25))


def d1(fn: Fn2, a: Mpf, b: Mpf) -> Mpf:
    """Return the derivative of fn with respect to its first input."""
    return diff(lambda t: fn(t, b), a)


def d2(fn: Fn2, a: Mpf, b: Mpf, *, one_sided: bool = False) -> Mpf:
    """Return the derivative of fn with respect to its second input."""
    if one_sided:
        return diff(lambda t: fn(a, t), b, direction=1)
    return diff(lambda t: fn(a, t), b)


def main() -> None:
    """Print the table."""
    print(
        f"# generator: tools/oracle/uncertain_reference.py; mpmath {mpmath.__version__} "
        f"at {mp.dps} digits"
    )
    print("function\tx1\tx2\tvalue\td_x1\td_x2")
    two = [
        ("moody", moody),
        ("alshul_1952", alshul),
        ("wood_1966", wood),
        ("churchill_1973", churchill_1973),
        ("eck_1973", eck),
        ("jain_1976", jain),
        ("swamee_jain_1976", swamee_jain),
        ("churchill_1977", churchill_1977),
        ("chen_1979", chen),
    ]
    for re_f, ed_f in RE_ED_POINTS:
        re, ed = mpf(re_f), mpf(ed_f)
        f, d_re, d_ed = colebrook(re, ed)
        print("\t".join(["colebrook", repr(re_f), repr(ed_f), fmt(f), fmt(d_re), fmt(d_ed)]))
        for name, fn in two:
            if name == "wood_1966" and ed_f == 0.0:
                continue
            v = fn(re, ed)
            g1 = d1(fn, re, ed)
            g2 = d2(fn, re, ed, one_sided=ed_f == 0.0)
            print("\t".join([name, repr(re_f), repr(ed_f), fmt(v), fmt(g1), fmt(g2)]))
    for w, h in ((0.2, 0.1), (0.05, 0.3)):
        a, b = mpf(w), mpf(h)
        print(
            "\t".join(
                [
                    "rectangular_hydraulic_diameter",
                    repr(w),
                    repr(h),
                    fmt(rectangular_hydraulic_diameter(a, b)),
                    fmt(d1(rectangular_hydraulic_diameter, a, b)),
                    fmt(d2(rectangular_hydraulic_diameter, a, b)),
                ]
            )
        )
        print(
            "\t".join(
                [
                    "annular_hydraulic_diameter",
                    repr(min(w, h)),
                    repr(max(w, h)),
                    fmt(annular_hydraulic_diameter(mpf(min(w, h)), mpf(max(w, h)))),
                    fmt(mpf(-2)),
                    fmt(mpf(2)),
                ]
            )
        )
    for a_f in (0.1, 0.5, 0.9):
        a = mpf(a_f)
        print(
            "\t".join(
                [
                    "rectangular_laminar_product",
                    repr(a_f),
                    "-",
                    fmt(rectangular_laminar_product(a)),
                    fmt(diff(rectangular_laminar_product, a)),
                    "-",
                ]
            )
        )
    for k_f in (0.1, 0.2, 0.5, 0.8):
        k = mpf(k_f)
        print(
            "\t".join(
                [
                    "annular_laminar_product",
                    repr(k_f),
                    "-",
                    fmt(annular_laminar_product(k)),
                    fmt(diff(annular_laminar_product, k)),
                    "-",
                ]
            )
        )
    part_3_rows()


def row(name: str, x1: str, x2: str, value: Mpf, d1_: str, d2_: str) -> None:
    """Print one row of the table."""
    print("\t".join([name, x1, x2, fmt(value), d1_, d2_]))


def part_3_rows() -> None:
    """Print the rows of the functions of part 3."""
    extra = [
        ("papaevangelo_2010", papaevangelo),
        ("brkic_2011_1", brkic_1),
        ("brkic_2011_2", brkic_2),
        ("fang_2011", fang),
        ("avci_karagoz_2009", avci),
    ]
    for re_f, ed_f in RE_ED_POINTS:
        re, ed = mpf(re_f), mpf(ed_f)
        f, d_re, d_ed = colebrook(re, ed)
        for name in ("clamond", "friction_factor"):
            print("\t".join([name, repr(re_f), repr(ed_f), fmt(f), fmt(d_re), fmt(d_ed)]))
        for name, fn in extra:
            if name == "fang_2011" and ed_f == 0.0:
                continue  # ed**1.1007 is not smooth at 0: the numerical derivative is not reliable
            v = fn(re, ed)
            g1 = d1(fn, re, ed)
            g2 = d2(fn, re, ed, one_sided=ed_f == 0.0)
            print("\t".join([name, repr(re_f), repr(ed_f), fmt(v), fmt(g1), fmt(g2)]))
    for re_f in (1000.0, 100.0):
        re = mpf(re_f)
        print(
            "\t".join(
                ["friction_factor", repr(re_f), "1e-4", fmt(64 / re), fmt(diff(laminar_f, re)), "0"]
            )
        )
    for re_f in (1000.0, 1e5, 2e6):
        re = mpf(re_f)
        for name, fn in (
            ("laminar", laminar_f),
            ("blasius", blasius_f),
            ("prandtl_von_karman_nikuradse", pkn_f),
        ):
            print("\t".join([name, repr(re_f), "-", fmt(fn(re)), fmt(diff(fn, re)), "-"]))
    for ed_f in (1e-4, 1e-2, 0.05):
        ed = mpf(ed_f)
        print(
            "\t".join(
                [
                    "von_karman",
                    "-",
                    repr(ed_f),
                    fmt(von_karman_f(ed)),
                    "-",
                    fmt(diff(von_karman_f, ed)),
                ]
            )
        )


if __name__ == "__main__":
    main()
