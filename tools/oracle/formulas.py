"""The formulas of ricemath-fluid-friction, written once for three number backends.

This is the only Python text of the formulas. `gen_fixtures.py` imports it.

Source of each formula: fluids (Caleb Bell, MIT), file fluids/friction.py, the docstring
formula and the code of the function of the same name (commit in the fixture header). The
papers were not read (`read: via fluids`). Each formula is written here new from that text;
no fluids code is imported by this file.

A formula is a Python function `f(M, re, ed)`. `M` is a backend:
  MP   mpmath at the working precision (route O, the oracle);
  F64  numpy float64 operations (a float evaluation, used only to set the tolerance factor k);
  F32  numpy float32 operations (the same for the f32 file).
`M.c("0.3164")` is a decimal constant of the formula text: exact in MP, the nearest value of
the type in F64 and F32 (through binary64, as `Float::from_f64` does in the crate).
"""

from __future__ import annotations

import math
from typing import Protocol, TYPE_CHECKING

import mpmath
import numpy as np
from mpmath import mpf

if TYPE_CHECKING:
    from collections.abc import Callable, Iterable


class MP:
    """Evaluate formulas with mpmath at the current working precision."""

    name = "mp"
    c = staticmethod(mpf)
    v = staticmethod(mpf)
    log = staticmethod(mpmath.log)
    log10 = staticmethod(mpmath.log10)
    exp = staticmethod(mpmath.exp)
    sqrt = staticmethod(mpmath.sqrt)
    cbrt = staticmethod(mpmath.cbrt)

    @staticmethod
    def pw(a: mpf, b: mpf) -> mpf:
        """Raise the base to the exponent without rounding through float."""
        return a**b


_Scalar = mpf | np.float32 | np.float64


class _Backend(Protocol):
    """Describe the scalar operations shared by the three oracle backends."""

    name: str
    c: Callable[[str], _Scalar]
    v: Callable[[_Scalar | float | str], _Scalar]
    log: Callable[[_Scalar], _Scalar]
    log10: Callable[[_Scalar], _Scalar]
    exp: Callable[[_Scalar], _Scalar]
    sqrt: Callable[[_Scalar], _Scalar]
    cbrt: Callable[[_Scalar], _Scalar]
    pw: Callable[[_Scalar, _Scalar], _Scalar]


def _np(t: type[np.float32 | np.float64]) -> type[_Backend]:
    class B:
        name = np.dtype(t).name
        c = staticmethod(lambda s: t(float(s)))
        v = staticmethod(t)
        log = staticmethod(np.log)
        log10 = staticmethod(np.log10)
        exp = staticmethod(np.exp)
        sqrt = staticmethod(np.sqrt)
        cbrt = staticmethod(np.cbrt)
        pw = staticmethod(np.power)

    return B


F64 = _np(np.float64)
F32 = _np(np.float32)


# ---- formulas (Darcy friction factor fd) -------------------------------------------------


def laminar(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the laminar Darcy friction factor."""
    del ed  # Keep the shared formula signature; roughness is unused.
    return M.c("64") / re


def blasius(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the blasius Darcy friction factor."""
    del ed  # Keep the shared formula signature; roughness is unused.
    return M.c("0.3164") / M.sqrt(M.sqrt(re))


def moody(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the moody Darcy friction factor."""
    c = M.c
    return c("4") * (c("1.375e-3") * (c("1") + M.cbrt(c("2e4") * ed + c("1e6") / re)))


def alshul_1952(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the alshul 1952 Darcy friction factor."""
    c = M.c
    return c("0.11") * M.sqrt(M.sqrt(c("68") / re + ed))


def wood_1966(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the wood 1966 Darcy friction factor."""
    c = M.c
    a1 = c("1.62") * M.pw(ed, c("0.134"))
    return (
        c("0.094") * M.pw(ed, c("0.225"))
        + c("0.53") * ed
        + c("88") * M.pw(ed, c("0.4")) * M.pw(re, -a1)
    )


def _inv_sq(M: type[_Backend], t: _Scalar) -> _Scalar:
    return M.c("1") / (t * t)


def _four_inv_sq(M: type[_Backend], t: _Scalar) -> _Scalar:
    return M.c("4") / (t * t)


def churchill_1973(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the churchill 1973 Darcy friction factor."""
    c = M.c
    return _inv_sq(M, c("-2") * M.log10(ed / c("3.7") + M.pw(c("7") / re, c("0.9"))))


def eck_1973(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the eck 1973 Darcy friction factor."""
    c = M.c
    return _inv_sq(M, c("-2") * M.log10(ed / c("3.715") + c("15") / re))


def jain_1976(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the jain 1976 Darcy friction factor."""
    c = M.c
    return _four_inv_sq(M, c("2.28") - c("4") * M.log10(ed + M.pw(c("29.843") / re, c("0.9"))))


def swamee_jain_1976(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the swamee jain 1976 Darcy friction factor."""
    c = M.c
    return _four_inv_sq(M, c("-4") * M.log10(M.pw(c("6.97") / re, c("0.9")) + ed / c("3.7")))


def churchill_1977(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the churchill 1977 Darcy friction factor."""
    c = M.c
    a3 = M.pw(c("37530") / re, c("16"))
    a2 = M.pw(c("2.457") * M.log(M.pw(c("7") / re, c("0.9")) + c("0.27") * ed), c("16"))
    ff = c("2") * M.pw(M.pw(c("8") / re, c("12")) + M.pw(a2 + a3, c("-1.5")), c("1") / c("12"))
    return c("4") * ff


def chen_1979(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the chen 1979 Darcy friction factor."""
    c = M.c
    a4 = M.pw(ed, c("1.1098")) / c("2.8257") + M.pw(c("7.149") / re, c("0.8981"))
    return _four_inv_sq(M, c("-4") * M.log10(ed / c("3.7065") - c("5.0452") / re * M.log10(a4)))


def round_1980(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the round 1980 Darcy friction factor."""
    c = M.c
    return _four_inv_sq(M, c("-3.6") * M.log10(re / (c("0.135") * re * ed + c("6.5"))))


def shacham_1980(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the shacham 1980 Darcy friction factor."""
    c = M.c
    inner = M.log10(ed / c("3.7") + c("14.5") / re)
    return _four_inv_sq(M, c("-4") * M.log10(ed / c("3.7") - c("5.02") / re * inner))


def barr_1981(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the barr 1981 Darcy friction factor."""
    c = M.c
    den = re * (c("1") + M.pw(re, c("0.52")) / c("29") * M.pw(ed, c("0.7")))
    return _inv_sq(M, c("-2") * M.log10(ed / c("3.7") + c("4.518") * M.log10(re / c("7")) / den))


def zigrang_sylvester_1(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the zigrang sylvester 1 Darcy friction factor."""
    c = M.c
    a5 = ed / c("3.7") + c("13") / re
    return _four_inv_sq(M, c("-4") * M.log10(ed / c("3.7") - c("5.02") / re * M.log10(a5)))


def zigrang_sylvester_2(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the zigrang sylvester 2 Darcy friction factor."""
    c = M.c
    a5 = ed / c("3.7") + c("13") / re
    a6 = ed / c("3.7") - c("5.02") / re * M.log10(a5)
    return _four_inv_sq(M, c("-4") * M.log10(ed / c("3.7") - c("5.02") / re * M.log10(a6)))


def haaland(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the haaland Darcy friction factor."""
    c = M.c
    return _four_inv_sq(M, c("-3.6") * M.log10(c("6.9") / re + M.pw(ed / c("3.7"), c("1.11"))))


def _serghides_ab(M: type[_Backend], re: _Scalar, ed: _Scalar) -> tuple[_Scalar, _Scalar]:
    c = M.c
    a = c("-2") * M.log10(ed / c("3.7") + c("12") / re)
    b = c("-2") * M.log10(ed / c("3.7") + c("2.51") * a / re)
    return a, b


def serghides_1(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the serghides 1 Darcy friction factor."""
    c = M.c
    a, b = _serghides_ab(M, re, ed)
    cc = c("-2") * M.log10(ed / c("3.7") + c("2.51") * b / re)
    return _inv_sq(M, a - (b - a) * (b - a) / (cc - c("2") * b + a))


def serghides_2(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the serghides 2 Darcy friction factor."""
    c = M.c
    a, b = _serghides_ab(M, re, ed)
    x1 = a - c("4.781")
    return _inv_sq(M, c("4.781") - x1 * x1 / (b - c("2") * a + c("4.781")))


def tsal_1989(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the tsal 1989 Darcy friction factor."""
    c = M.c
    a = c("0.11") * M.sqrt(M.sqrt(c("68") / re + ed))
    return a if a >= c("0.018") else c("0.0028") + c("0.85") * a


def manadilli_1997(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the manadilli 1997 Darcy friction factor."""
    c = M.c
    return _inv_sq(
        M, c("-2") * M.log10(ed / c("3.7") + c("95") * M.pw(re, c("-0.983")) - c("96.82") / re)
    )


def romeo_2002(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the romeo 2002 Darcy friction factor."""
    c = M.c
    inner = M.pw(ed / c("7.7918"), c("0.9924")) + M.pw(
        c("5.3326") / (c("208.815") + re), c("0.9345")
    )
    mid = ed / c("3.827") - c("4.567") / re * M.log10(inner)
    return _inv_sq(M, c("-2") * M.log10(ed / c("3.7065") - c("5.0272") / re * M.log10(mid)))


def sonnad_goudar_2006(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the sonnad goudar 2006 Darcy friction factor."""
    c = M.c
    s = c("0.124") * ed * re + M.log(c("0.4587") * re)
    return _inv_sq(M, c("0.8686") * M.log(c("0.4587") * re / M.pw(s, s / (s + c("1")))))


def rao_kumar_2007(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the rao kumar 2007 Darcy friction factor."""
    c = M.c
    t = M.log(re / c("6.5"))
    beta = c("1") - c("0.55") * M.exp(c("-0.33") * t * t)
    return _inv_sq(
        M, c("2") * M.log10(c("1") / ((c("2") * ed * beta) * (c("0.444") / re + c("0.135"))))
    )


def buzzelli_2008(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the buzzelli 2008 Darcy friction factor."""
    c = M.c
    b1 = (c("0.774") * M.log(re) - c("1.41")) / (c("1") + c("1.32") * M.sqrt(ed))
    b2 = ed / c("3.7") * re + c("2.51") * b1
    return _inv_sq(M, b1 - (b1 + c("2") * M.log10(b2 / re)) / (c("1") + c("2.18") / b2))


def avci_karagoz_2009(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the avci karagoz 2009 Darcy friction factor."""
    c = M.c
    t = M.log(re) - M.log(c("1") + c("0.01") * re * ed * (c("1") + c("10") * M.sqrt(ed)))
    return c("6.4") * M.pw(t, c("-2.4"))


def papaevangelo_2010(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the papaevangelo 2010 Darcy friction factor."""
    c = M.c
    x1 = c("7") - M.log10(re)
    t = M.log10(ed / c("3.615") + c("7.366") * M.pw(re, c("-0.9142")))
    return (c("0.2479") - c("0.0000947") * x1 * x1 * x1 * x1) / (t * t)


def _brkic_beta(M: type[_Backend], re: _Scalar) -> _Scalar:
    c = M.c
    return M.log(re / (c("1.816") * M.log(c("1.1") * re / M.log(c("1") + c("1.1") * re))))


def brkic_2011_1(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the brkic 2011 1 Darcy friction factor."""
    c = M.c
    beta = _brkic_beta(M, re)
    return _inv_sq(M, c("-2") * M.log10(M.pw(c("10"), c("-0.4343") * beta) + ed / c("3.71")))


def brkic_2011_2(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the brkic 2011 2 Darcy friction factor."""
    c = M.c
    beta = _brkic_beta(M, re)
    return _inv_sq(M, c("-2") * M.log10(c("2.18") * beta / re + ed / c("3.71")))


def fang_2011(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the fang 2011 Darcy friction factor."""
    c = M.c
    t = M.log(
        c("0.234") * M.pw(ed, c("1.1007"))
        - c("60.525") * M.pw(re, c("-1.1105"))
        + c("56.291") * M.pw(re, c("-1.0712"))
    )
    return c("1.613") / (t * t)


def von_karman(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Evaluate the von karman Darcy friction factor."""
    del re  # Keep the shared formula signature; Reynolds number is unused.
    x = M.log10(ed / M.c("3.7"))
    return M.c("0.25") / (x * x)


def clamond(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Clamond (2009), the two-step form of fluids `Clamond(Re, eD, fast=False)`.

    The constants are the exact expressions that fluids names in its comments:
    log(10)/18.574, log(log(10)/5.02) and (0.5*log(10))**2. The second
    constant of the fluids code is the negative of its comment: it is log(5.02/log(10)).
    """
    c = M.c
    if M is MP:
        k1 = mpmath.log(10) / mpf("18.574")
        k2 = mpmath.log(mpf("5.02") / mpmath.log(10))
        k3 = (mpmath.log(10) / 2) ** 2
    else:
        k1 = c("0.1239681863354175460160858261654858382699")
        k2 = c("0.7793974884556819406441139701653776731705")
        k3 = c("1.325474527619599502640416597148504422899")
    one, third = c("1"), c("1") / c("3")
    x1 = ed * re * k1
    x2 = M.log(re) - k2
    f = x2 - c("0.2")
    x1f = x1 + f
    x1f1 = one + x1f
    e = (M.log(x1f) - c("0.2")) / x1f1
    f = f - (x1f1 + c("0.5") * e) * e * x1f / (x1f1 + e * (one + third * e))
    x1f = x1 + f
    x1f1 = one + x1f
    e = (M.log(x1f) + f - x2) / x1f1
    b = x1f1 + e * (one + third * e)
    f = b / (b * f - ((x1f1 + c("0.5") * e) * e * x1f))
    return k3 * (f * f)


def colebrook_residual(y: _Scalar, re: _Scalar, ed: _Scalar) -> mpf:
    """Colebrook in y = 1/sqrt(fd): y + 2 log10(eD/3.7 + 2.51 y / Re) (mpmath)."""
    return y + 2 * mpmath.log10(ed / mpf("3.7") + mpf("2.51") * y / re)


_COLEBROOK = {}


def colebrook_mp(re: _Scalar | str | float, ed: _Scalar | str | float, dps: int) -> mpf | None:
    """Solve the implicit Colebrook equation by bisection at `dps` digits.

    Check the residual at that precision. Return fd = 1/y^2, or None (no solution).
    """
    key = (re, ed)
    if key in _COLEBROOK:
        return _COLEBROOK[key]
    re, ed = mpf(re), mpf(ed)
    if ed / mpf("3.7") >= 1:
        _COLEBROOK[key] = None
        return None
    lo = mpf(10) ** -300
    assert colebrook_residual(lo, re, ed) < 0
    hi = mpf(1)
    while colebrook_residual(hi, re, ed) <= 0:
        hi *= 2
    for _ in range(4000):
        mid = (lo + hi) / 2
        if colebrook_residual(mid, re, ed) < 0:
            lo = mid
        else:
            hi = mid
        if hi - lo <= mpf(10) ** (-(dps - 4)) * hi:
            break
    y = (lo + hi) / 2
    res = abs(colebrook_residual(y, re, ed))
    assert res <= mpf(10) ** (-(dps - 8)) * y, f"Colebrook residual {res} at Re={re}, eD={ed}"
    fd = 1 / (y * y)
    _COLEBROOK[key] = fd
    return fd


def colebrook(M: type[_Backend], re: _Scalar, ed: _Scalar) -> mpf | None:
    """Evaluate the Colebrook oracle through the mpmath backend."""
    assert M is MP
    return colebrook_mp(re, ed, mpmath.mp.dps)


def prandtl_von_karman_nikuradse(M: type[_Backend], re: _Scalar, ed: _Scalar) -> mpf | None:
    """Evaluate the smooth-pipe Colebrook limit with mpmath."""
    del ed  # Keep the shared formula signature; roughness is unused.
    assert M is MP
    return colebrook_mp(re, mpf(0), mpmath.mp.dps)


def friction_factor(M: type[_Backend], re: _Scalar, ed: _Scalar) -> _Scalar:
    """Dispatch to laminar below Re = 2040, otherwise to Clamond.

    Match fluids LAMINAR_TRANSITION_PIPE and the default `friction_factor` method.
    """
    return laminar(M, re, ed) if re < M.c("2040") else clamond(M, re, ed)


# ---- the function table ------------------------------------------------------------------
# name: (formula, fluids function name, arguments, stated range (Re_min, Re_max, eD_min, eD_max),
#        backends that can evaluate it in floats)
# Arguments: "re_ed", "re" (no eD) or "ed" (no Re). The stated ranges are the table `fmethods`
# of fluids/friction.py (None = no range stated); for blasius, clamond, laminar and
# prandtl_von_karman_nikuradse they are the ranges of the docstring notes.

EXPLICIT = [
    ("moody", "Moody", (4e3, 1e8, 0.0, 0.01)),
    ("alshul_1952", "Alshul_1952", None),
    ("wood_1966", "Wood_1966", (4e3, 5e7, 1e-5, 0.04)),
    ("churchill_1973", "Churchill_1973", None),
    ("eck_1973", "Eck_1973", None),
    ("jain_1976", "Jain_1976", (5e3, 1e7, 4e-5, 0.05)),
    ("swamee_jain_1976", "Swamee_Jain_1976", (5e3, 1e8, 1e-6, 0.05)),
    ("churchill_1977", "Churchill_1977", None),
    ("chen_1979", "Chen_1979", (4e3, 4e8, 1e-7, 0.05)),
    ("round_1980", "Round_1980", (4e3, 4e8, 0.0, 0.05)),
    ("shacham_1980", "Shacham_1980", (4e3, 4e8, None, None)),
    ("barr_1981", "Barr_1981", None),
    ("zigrang_sylvester_1", "Zigrang_Sylvester_1", (4e3, 1e8, 4e-5, 0.05)),
    ("zigrang_sylvester_2", "Zigrang_Sylvester_2", (4e3, 1e8, 4e-5, 0.05)),
    ("haaland", "Haaland", (4e3, 1e8, 1e-6, 0.05)),
    ("serghides_1", "Serghides_1", None),
    ("serghides_2", "Serghides_2", None),
    ("tsal_1989", "Tsal_1989", (4e3, 1e8, 0.0, 0.05)),
    ("manadilli_1997", "Manadilli_1997", (5245.0, 1e8, 0.0, 0.05)),
    ("romeo_2002", "Romeo_2002", (3e3, 1.5e8, 0.0, 0.05)),
    ("sonnad_goudar_2006", "Sonnad_Goudar_2006", (4e3, 1e8, 1e-6, 0.05)),
    ("rao_kumar_2007", "Rao_Kumar_2007", None),
    ("buzzelli_2008", "Buzzelli_2008", None),
    ("avci_karagoz_2009", "Avci_Karagoz_2009", None),
    ("papaevangelo_2010", "Papaevangelo_2010", (1e4, 1e7, 1e-5, 1e-3)),
    ("brkic_2011_1", "Brkic_2011_1", None),
    ("brkic_2011_2", "Brkic_2011_2", None),
    ("fang_2011", "Fang_2011", (3e3, 1e8, 0.0, 0.05)),
]

# The range used for the band check of a correlation with no stated range.
COMMON_RANGE = (4e3, 1e8, 0.0, 0.05)

RE_GRID = [3e3, 4e3, 5e3, 1e4, 3e4, 1e5, 3e5, 1e6, 3e6, 1e7, 3e7, 1e8, 1.5e8, 4e8]
ED_GRID = [0.0, 1e-7, 1e-6, 1e-5, 4e-5, 1e-4, 1e-3, 1e-2, 0.04, 0.05]
# Example inputs of the fluids docstrings: (1E5, 1E-4) for every correlation of the table.
EXAMPLES = [(1e5, 1e-4)]


def grid(res: Iterable[float], eds: Iterable[float]) -> list[tuple[float, float]]:
    """Return the input grid followed by any missing example inputs."""
    out = [(r, e) for e in eds for r in res]
    for p in EXAMPLES:
        if p not in out:
            out.append(p)
    return out


def half_decades(lo: float, hi: float) -> list[float]:
    """Return powers of ten spaced by half a decade between the limits."""
    return [
        10.0 ** (k / 2) for k in range(round(2 * math.log10(lo)), round(2 * math.log10(hi)) + 1)
    ]


FUNCTIONS = []
for _name, _fl, _rng in EXPLICIT:
    FUNCTIONS.append((_name, globals()[_name], _fl, "re_ed", _rng, grid(RE_GRID, ED_GRID), True))

FUNCTIONS += [
    # Docstring of fluids Clamond: confirmed for 10 < Re < 1E12 and 0 < eD < 0.01.
    (
        "clamond",
        clamond,
        "Clamond",
        "re_ed",
        (10.0, 1e12, 0.0, 0.01),
        grid([10.0, 100.0, 1000.0, *RE_GRID, 10000000000.0, 1000000000000.0], ED_GRID),
        True,
    ),
    # Docstring of fluids Blasius: developed for 3000 < Re < 200000.
    (
        "blasius",
        blasius,
        "Blasius",
        "re",
        (3e3, 2e5, None, None),
        [(r, None) for r in [1e3, 3e3, 4e3, 1e4, 3e4, 1e5, 2e5, 1e6, 1e8]],
        True,
    ),
    (
        "prandtl_von_karman_nikuradse",
        prandtl_von_karman_nikuradse,
        "Prandtl_von_Karman_Nikuradse",
        "re",
        (4e3, 1e8, None, None),
        [(r, None) for r in half_decades(1.0, 1e12)],
        False,
    ),
    (
        "von_karman",
        von_karman,
        "von_Karman",
        "ed",
        (None, None, 0.0, 0.05),
        [(None, e) for e in [*ED_GRID, 0.1]],
        True,
    ),
    # Docstring of fluids friction_laminar: valid for Re < 2040 in a round pipe.
    (
        "laminar",
        laminar,
        "friction_laminar",
        "re",
        (None, 2040.0, None, None),
        [
            (r, None)
            for r in [1e-3, 0.1, 1.0, 10.0, 64.0, 128.0, 1e3, 2e3, 2039.0, 2040.0, 1e4, 1e8]
        ],
        True,
    ),
    (
        "colebrook",
        colebrook,
        "Colebrook",
        "re_ed",
        (None, None, 0.0, None),
        [
            *grid(
                [*half_decades(1.0, 1000000000000.0), 2040.0, 4000.0],
                [0.0, 1e-12, 1e-08, 1e-06, 1e-05, 0.0001, 0.001, 0.01, 0.05, 0.1],
            ),
            (104800000000.0, 2.55e-08),
            (1000000000000000.0, 0.0),
            (1000000000000000.0, 0.0001),
            (1e20, 0.0001),
            (1e50, 0.0),
            (1e50, 0.0001),
            (1000000000000.0, 0.5),
            (100000000.0, 1.0),
        ],
        False,
    ),
    (
        "friction_factor",
        friction_factor,
        "friction_factor",
        "re_ed",
        (None, None, 0.0, None),
        grid([1.0, 100.0, 2000.0, 2039.0, 2040.0, 2041.0, 4e3, 1e5, 1e8], [0.0, 1e-4, 1e-2]),
        True,
    ),
]
