# Copyright (c) 2026 Kevin J. Rice
"""Typed friction factors and stable native method identifiers."""

import ctypes as ct
from collections.abc import Callable

from ._errors import FrictionError, InvalidInputError, NoValueError, UnknownMethodError
from ._native import LIB, PARAMETERS, Method

if LIB.rm_friction_method_count() != len(Method) or any(
    LIB.rm_friction_method_name(m).decode() != m.name.lower() for m in Method
):
    message = "C library and Python method table do not match"
    raise ImportError(message)
LAMINAR_TRANSITION_PIPE: float = LIB.rm_friction_laminar_transition_pipe()


def _call(name: str, *args: float) -> float:
    if name.startswith("friction_factor_with") and not -(2**31) <= args[0] < 2**31:
        args = (-1, *args[1:])
    output = ct.c_float() if name.endswith("_f32") else ct.c_double()
    status = getattr(LIB, "rm_friction_" + name)(*args, ct.byref(output))
    if status:
        parameters = PARAMETERS[name.removesuffix("_f32")]
        position = LIB.rm_friction_status_input(status)
        parameter = parameters[position] if 0 <= position < len(parameters) else None
        error = {1: InvalidInputError, 2: NoValueError, 6: UnknownMethodError}.get(
            LIB.rm_friction_status_kind(status),
            FrictionError,
        )
        raise error(status, LIB.rm_friction_status_name(status).decode(), parameter)
    return output.value


def _unary(name: str) -> Callable[[float], float]:
    def evaluate(re: float) -> float:
        """Return the Darcy friction factor for a Reynolds number."""
        return _call(name, re)

    return evaluate


def _binary(name: str) -> Callable[[float, float], float]:
    def evaluate(re: float, ed: float) -> float:
        """Return the Darcy friction factor for Reynolds number and roughness."""
        return _call(name, re, ed)

    return evaluate


laminar = _unary("laminar")
laminar_f32 = _unary("laminar_f32")
blasius = _unary("blasius")
blasius_f32 = _unary("blasius_f32")
prandtl_von_karman_nikuradse = _unary("prandtl_von_karman_nikuradse")
prandtl_von_karman_nikuradse_f32 = _unary("prandtl_von_karman_nikuradse_f32")
colebrook = _binary("colebrook")
colebrook_f32 = _binary("colebrook_f32")
clamond = _binary("clamond")
clamond_f32 = _binary("clamond_f32")
friction_factor = _binary("friction_factor")
friction_factor_f32 = _binary("friction_factor_f32")


def von_karman(ed: float) -> float:
    """Return the Darcy friction factor using von_karman."""
    return _call("von_karman", ed)


def von_karman_f32(ed: float) -> float:
    """Return the Darcy friction factor using von_karman."""
    return _call("von_karman_f32", ed)


def friction_factor_with(method: Method | int, re: float, ed: float) -> float:
    """Return the Darcy friction factor using friction_factor_with."""
    return _call("friction_factor_with", method, re, ed)


def friction_factor_with_f32(method: Method | int, re: float, ed: float) -> float:
    """Return the Darcy friction factor using friction_factor_with."""
    return _call("friction_factor_with_f32", method, re, ed)


def moody(re: float, ed: float) -> float:
    """Return the Darcy friction factor using moody.

    Moody's Darcy friction factor: `fd = 0.0055 * (1 + (20000 * ed + 1000000 / re)^(1/3))`.
    This is four times the Fanning factor in the spec.

    Source: `fluids/friction.py`, function `Moody`; paper `read: via fluids`; papers read
    via fluids.
    """
    return _call("moody", re, ed)


def moody_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using moody.

    Moody's Darcy friction factor: `fd = 0.0055 * (1 + (20000 * ed + 1000000 / re)^(1/3))`.
    This is four times the Fanning factor in the spec.

    Source: `fluids/friction.py`, function `Moody`; paper `read: via fluids`; papers read
    via fluids.
    """
    return _call("moody_f32", re, ed)


def alshul_1952(re: float, ed: float) -> float:
    """Return the Darcy friction factor using alshul_1952.

    Alshul's Darcy friction factor: `fd = 0.11 * (68 / re + ed)^0.25`.

    Source: `fluids/friction.py`, function `Alshul_1952`; paper `read: via fluids`; papers
    read via fluids.
    """
    return _call("alshul_1952", re, ed)


def alshul_1952_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using alshul_1952.

    Alshul's Darcy friction factor: `fd = 0.11 * (68 / re + ed)^0.25`.

    Source: `fluids/friction.py`, function `Alshul_1952`; paper `read: via fluids`; papers
    read via fluids.
    """
    return _call("alshul_1952_f32", re, ed)


def wood_1966(re: float, ed: float) -> float:
    """Return the Darcy friction factor using wood_1966.

    Wood's Darcy friction factor: `fd = 0.094 * ed^0.225 + 0.53 * ed + 88 * ed^0.4 *
    re^(-a)`, where `a = 1.62 * ed^0.134`.

    Source: `fluids/friction.py`, function `Wood_1966`; paper `read: via fluids`; papers
    read via fluids.
    """
    return _call("wood_1966", re, ed)


def wood_1966_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using wood_1966.

    Wood's Darcy friction factor: `fd = 0.094 * ed^0.225 + 0.53 * ed + 88 * ed^0.4 *
    re^(-a)`, where `a = 1.62 * ed^0.134`.

    Source: `fluids/friction.py`, function `Wood_1966`; paper `read: via fluids`; papers
    read via fluids.
    """
    return _call("wood_1966_f32", re, ed)


def churchill_1973(re: float, ed: float) -> float:
    """Return the Darcy friction factor using churchill_1973.

    Churchill's 1973 Darcy friction factor: `1 / sqrt(fd) = -2 * log10(ed / 3.7 + (7 /
    re)^0.9)`.

    Source: `fluids/friction.py`, function `Churchill_1973`; paper `read: via fluids`;
    papers read via fluids.
    """
    return _call("churchill_1973", re, ed)


def churchill_1973_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using churchill_1973.

    Churchill's 1973 Darcy friction factor: `1 / sqrt(fd) = -2 * log10(ed / 3.7 + (7 /
    re)^0.9)`.

    Source: `fluids/friction.py`, function `Churchill_1973`; paper `read: via fluids`;
    papers read via fluids.
    """
    return _call("churchill_1973_f32", re, ed)


def eck_1973(re: float, ed: float) -> float:
    """Return the Darcy friction factor using eck_1973.

    Eck's Darcy friction factor: `1 / sqrt(fd) = -2 * log10(ed / 3.715 + 15 / re)`.

    Source: `fluids/friction.py`, function `Eck_1973`; paper `read: via fluids`; papers read
    via fluids.
    """
    return _call("eck_1973", re, ed)


def eck_1973_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using eck_1973.

    Eck's Darcy friction factor: `1 / sqrt(fd) = -2 * log10(ed / 3.715 + 15 / re)`.

    Source: `fluids/friction.py`, function `Eck_1973`; paper `read: via fluids`; papers read
    via fluids.
    """
    return _call("eck_1973_f32", re, ed)


def jain_1976(re: float, ed: float) -> float:
    """Return the Darcy friction factor using jain_1976.

    Jain (1976) Darcy friction factor. With `s = 2.28 - 4 log10(ed + (29.843 / re)^0.9)`,
    returns `4 / s^2`.

    Source: `fluids/friction.py`, function `Jain_1976`; papers read via fluids.
    """
    return _call("jain_1976", re, ed)


def jain_1976_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using jain_1976.

    Jain (1976) Darcy friction factor. With `s = 2.28 - 4 log10(ed + (29.843 / re)^0.9)`,
    returns `4 / s^2`.

    Source: `fluids/friction.py`, function `Jain_1976`; papers read via fluids.
    """
    return _call("jain_1976_f32", re, ed)


def swamee_jain_1976(re: float, ed: float) -> float:
    """Return the Darcy friction factor using swamee_jain_1976.

    Swamee-Jain (1976) Darcy friction factor. With `s = -4 log10((6.97 / re)^0.9 + ed /
    3.7)`, returns `4 / s^2`.

    Source: `fluids/friction.py`, function `Swamee_Jain_1976`; papers read via fluids.
    """
    return _call("swamee_jain_1976", re, ed)


def swamee_jain_1976_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using swamee_jain_1976.

    Swamee-Jain (1976) Darcy friction factor. With `s = -4 log10((6.97 / re)^0.9 + ed /
    3.7)`, returns `4 / s^2`.

    Source: `fluids/friction.py`, function `Swamee_Jain_1976`; papers read via fluids.
    """
    return _call("swamee_jain_1976_f32", re, ed)


def churchill_1977(re: float, ed: float) -> float:
    """Return the Darcy friction factor using churchill_1977.

    Churchill (1977) Darcy friction factor across flow regimes. Returns `8 [(8/re)^12 + (A2
    + A3)^(-1.5)]^(1/12)`, where `A2 = {2.457 ln[(7/re)^0.9 + 0.27 ed]}^16` and `A3 =
    (37530/re)^16`.

    Source: `fluids/friction.py`, function `Churchill_1977`; papers read via fluids.
    """
    return _call("churchill_1977", re, ed)


def churchill_1977_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using churchill_1977.

    Churchill (1977) Darcy friction factor across flow regimes. Returns `8 [(8/re)^12 + (A2
    + A3)^(-1.5)]^(1/12)`, where `A2 = {2.457 ln[(7/re)^0.9 + 0.27 ed]}^16` and `A3 =
    (37530/re)^16`.

    Source: `fluids/friction.py`, function `Churchill_1977`; papers read via fluids.
    """
    return _call("churchill_1977_f32", re, ed)


def chen_1979(re: float, ed: float) -> float:
    """Return the Darcy friction factor using chen_1979.

    Chen (1979) Darcy friction factor. With `A4 = ed^1.1098 / 2.8257 + (7.149/re)^0.8981`
    and `s = -4 log10(ed/3.7065 - (5.0452/re) log10(A4))`, returns `4 / s^2`.

    Source: `fluids/friction.py`, function `Chen_1979`; papers read via fluids.
    """
    return _call("chen_1979", re, ed)


def chen_1979_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using chen_1979.

    Chen (1979) Darcy friction factor. With `A4 = ed^1.1098 / 2.8257 + (7.149/re)^0.8981`
    and `s = -4 log10(ed/3.7065 - (5.0452/re) log10(A4))`, returns `4 / s^2`.

    Source: `fluids/friction.py`, function `Chen_1979`; papers read via fluids.
    """
    return _call("chen_1979_f32", re, ed)


def round_1980(re: float, ed: float) -> float:
    """Return the Darcy friction factor using round_1980.

    Round (1980) Darcy friction factor. With `s = -3.6 log10(re / (0.135 re ed + 6.5))`,
    returns `4 / s^2`.

    Source: `fluids/friction.py`, function `Round_1980`; papers read via fluids.
    """
    return _call("round_1980", re, ed)


def round_1980_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using round_1980.

    Round (1980) Darcy friction factor. With `s = -3.6 log10(re / (0.135 re ed + 6.5))`,
    returns `4 / s^2`.

    Source: `fluids/friction.py`, function `Round_1980`; papers read via fluids.
    """
    return _call("round_1980_f32", re, ed)


def shacham_1980(re: float, ed: float) -> float:
    """Return the Darcy friction factor using shacham_1980.

    Darcy friction factor from Shacham (1980). With `a = ed/3.7`, `t = -4 log10(a -
    (5.02/re) log10(a + 14.5/re))`,

    Source: `fluids/friction.py`, function `Shacham_1980`; papers read via fluids.
    """
    return _call("shacham_1980", re, ed)


def shacham_1980_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using shacham_1980.

    Darcy friction factor from Shacham (1980). With `a = ed/3.7`, `t = -4 log10(a -
    (5.02/re) log10(a + 14.5/re))`,

    Source: `fluids/friction.py`, function `Shacham_1980`; papers read via fluids.
    """
    return _call("shacham_1980_f32", re, ed)


def barr_1981(re: float, ed: float) -> float:
    """Return the Darcy friction factor using barr_1981.

    Darcy friction factor from Barr (1981). With `a = ed/3.7 + 4.518 log10(re/7)/(re (1 +
    re^0.52 ed^0.7/29))`,

    Source: `fluids/friction.py`, function `Barr_1981`; papers read via fluids.
    """
    return _call("barr_1981", re, ed)


def barr_1981_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using barr_1981.

    Darcy friction factor from Barr (1981). With `a = ed/3.7 + 4.518 log10(re/7)/(re (1 +
    re^0.52 ed^0.7/29))`,

    Source: `fluids/friction.py`, function `Barr_1981`; papers read via fluids.
    """
    return _call("barr_1981_f32", re, ed)


def zigrang_sylvester_1(re: float, ed: float) -> float:
    """Return the Darcy friction factor using zigrang_sylvester_1.

    Darcy friction factor from the first Zigrang-Sylvester (1982) approximation. With `a =
    ed/3.7`, `A5 = a + 13/re`, and `t = -4 log10(a - (5.02/re) log10(A5))`, the Darcy factor
    is `4/t^2`.

    Source: `fluids/friction.py`, function `Zigrang_Sylvester_1`; papers read via fluids.
    """
    return _call("zigrang_sylvester_1", re, ed)


def zigrang_sylvester_1_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using zigrang_sylvester_1.

    Darcy friction factor from the first Zigrang-Sylvester (1982) approximation. With `a =
    ed/3.7`, `A5 = a + 13/re`, and `t = -4 log10(a - (5.02/re) log10(A5))`, the Darcy factor
    is `4/t^2`.

    Source: `fluids/friction.py`, function `Zigrang_Sylvester_1`; papers read via fluids.
    """
    return _call("zigrang_sylvester_1_f32", re, ed)


def zigrang_sylvester_2(re: float, ed: float) -> float:
    """Return the Darcy friction factor using zigrang_sylvester_2.

    Darcy friction factor from the second Zigrang-Sylvester (1982) approximation. With `a =
    ed/3.7`, `A5 = a + 13/re`, `A6 = a - (5.02/re) log10(A5)`, and `t = -4 log10(a -
    (5.02/re) log10(A6))`, the Darcy factor is `4/t^2`.

    Source: `fluids/friction.py`, function `Zigrang_Sylvester_2`; papers read via fluids.
    """
    return _call("zigrang_sylvester_2", re, ed)


def zigrang_sylvester_2_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using zigrang_sylvester_2.

    Darcy friction factor from the second Zigrang-Sylvester (1982) approximation. With `a =
    ed/3.7`, `A5 = a + 13/re`, `A6 = a - (5.02/re) log10(A5)`, and `t = -4 log10(a -
    (5.02/re) log10(A6))`, the Darcy factor is `4/t^2`.

    Source: `fluids/friction.py`, function `Zigrang_Sylvester_2`; papers read via fluids.
    """
    return _call("zigrang_sylvester_2_f32", re, ed)


def haaland(re: float, ed: float) -> float:
    """Return the Darcy friction factor using haaland.

    Darcy friction factor from Haaland (1983). With `a = (ed/3.7)^1.11 + 6.9/re`, the Darcy
    factor is `1/(-1.8 log10(a))^2`, evaluated as `4/(-3.6 log10(a))^2` as in fluids.

    Source: `fluids/friction.py`, function `Haaland`; papers read via fluids.
    """
    return _call("haaland", re, ed)


def haaland_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using haaland.

    Darcy friction factor from Haaland (1983). With `a = (ed/3.7)^1.11 + 6.9/re`, the Darcy
    factor is `1/(-1.8 log10(a))^2`, evaluated as `4/(-3.6 log10(a))^2` as in fluids.

    Source: `fluids/friction.py`, function `Haaland`; papers read via fluids.
    """
    return _call("haaland_f32", re, ed)


def serghides_1(re: float, ed: float) -> float:
    """Return the Darcy friction factor using serghides_1.

    Serghides' first correlation: `f = [A - (B-A)^2/(C-2B+A)]^-2`, where `A = -2
    log10(ed/3.7 + 12/re)`, `B = -2 log10(ed/3.7 + 2.51 A/re)`, and `C = -2 log10(ed/3.7 +
    2.51 B/re)`.

    Source: `fluids/friction.py`, `Serghides_1`; papers read via fluids.
    """
    return _call("serghides_1", re, ed)


def serghides_1_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using serghides_1.

    Serghides' first correlation: `f = [A - (B-A)^2/(C-2B+A)]^-2`, where `A = -2
    log10(ed/3.7 + 12/re)`, `B = -2 log10(ed/3.7 + 2.51 A/re)`, and `C = -2 log10(ed/3.7 +
    2.51 B/re)`.

    Source: `fluids/friction.py`, `Serghides_1`; papers read via fluids.
    """
    return _call("serghides_1_f32", re, ed)


def serghides_2(re: float, ed: float) -> float:
    """Return the Darcy friction factor using serghides_2.

    Serghides' second correlation: `f = [4.781 - (A-4.781)^2/(B-2A+4.781)]^-2`, where `A =
    -2 log10(ed/3.7 + 12/re)` and `B = -2 log10(ed/3.7 + 2.51 A/re)`.

    Source: `fluids/friction.py`, `Serghides_2`; papers read via fluids.
    """
    return _call("serghides_2", re, ed)


def serghides_2_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using serghides_2.

    Serghides' second correlation: `f = [4.781 - (A-4.781)^2/(B-2A+4.781)]^-2`, where `A =
    -2 log10(ed/3.7 + 12/re)` and `B = -2 log10(ed/3.7 + 2.51 A/re)`.

    Source: `fluids/friction.py`, `Serghides_2`; papers read via fluids.
    """
    return _call("serghides_2_f32", re, ed)


def tsal_1989(re: float, ed: float) -> float:
    """Return the Darcy friction factor using tsal_1989.

    Tsal's correlation: `A = 0.11 (68/re + ed)^0.25`; `f = A` for `A >= 0.018`, otherwise `f
    = 0.0028 + 0.85 A`.

    Source: `fluids/friction.py`, `Tsal_1989`; Tsal (1989), paper `read: via fluids`.;
    papers read via fluids.
    """
    return _call("tsal_1989", re, ed)


def tsal_1989_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using tsal_1989.

    Tsal's correlation: `A = 0.11 (68/re + ed)^0.25`; `f = A` for `A >= 0.018`, otherwise `f
    = 0.0028 + 0.85 A`.

    Source: `fluids/friction.py`, `Tsal_1989`; Tsal (1989), paper `read: via fluids`.;
    papers read via fluids.
    """
    return _call("tsal_1989_f32", re, ed)


def manadilli_1997(re: float, ed: float) -> float:
    """Return the Darcy friction factor using manadilli_1997.

    Manadilli's correlation: `1/sqrt(f) = -2 log10(ed/3.7 + 95/re^0.983 - 96.82/re)`.

    Source: `fluids/friction.py`, `Manadilli_1997`; Manadilli (1997); papers read via
    fluids.
    """
    return _call("manadilli_1997", re, ed)


def manadilli_1997_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using manadilli_1997.

    Manadilli's correlation: `1/sqrt(f) = -2 log10(ed/3.7 + 95/re^0.983 - 96.82/re)`.

    Source: `fluids/friction.py`, `Manadilli_1997`; Manadilli (1997); papers read via
    fluids.
    """
    return _call("manadilli_1997_f32", re, ed)


def romeo_2002(re: float, ed: float) -> float:
    """Return the Darcy friction factor using romeo_2002.

    Romeo's correlation: `I = (ed/7.7918)^0.9924 + (5.3326/(208.815+re))^0.9345`, `M =
    ed/3.827 - (4.567/re) log10(I)`, and `1/sqrt(f) = -2 log10(ed/3.7065 - (5.0272/re)
    log10(M))`.

    Source: `fluids/friction.py`, `Romeo_2002`; Romeo, Royo and Monzon (2002); papers read
    via fluids.
    """
    return _call("romeo_2002", re, ed)


def romeo_2002_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using romeo_2002.

    Romeo's correlation: `I = (ed/7.7918)^0.9924 + (5.3326/(208.815+re))^0.9345`, `M =
    ed/3.827 - (4.567/re) log10(I)`, and `1/sqrt(f) = -2 log10(ed/3.7065 - (5.0272/re)
    log10(M))`.

    Source: `fluids/friction.py`, `Romeo_2002`; Romeo, Royo and Monzon (2002); papers read
    via fluids.
    """
    return _call("romeo_2002_f32", re, ed)


def sonnad_goudar_2006(re: float, ed: float) -> float:
    """Return the Darcy friction factor using sonnad_goudar_2006.

    Sonnad-Goudar (2006) Darcy friction factor. With `S = 0.1240 ed Re + ln(0.4587 Re)`, the
    formula is `1/sqrt(fd) = 0.8686 ln(0.4587 Re / S^(S/(S+1)))`.

    Source: `fluids/friction.py`, `Sonnad_Goudar_2006`; papers read via fluids.
    """
    return _call("sonnad_goudar_2006", re, ed)


def sonnad_goudar_2006_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using sonnad_goudar_2006.

    Sonnad-Goudar (2006) Darcy friction factor. With `S = 0.1240 ed Re + ln(0.4587 Re)`, the
    formula is `1/sqrt(fd) = 0.8686 ln(0.4587 Re / S^(S/(S+1)))`.

    Source: `fluids/friction.py`, `Sonnad_Goudar_2006`; papers read via fluids.
    """
    return _call("sonnad_goudar_2006_f32", re, ed)


def rao_kumar_2007(re: float, ed: float) -> float:
    """Return the Darcy friction factor using rao_kumar_2007.

    Rao-Kumar (2007) Darcy friction factor. With `beta = 1 - 0.55 exp(-0.33 ln(Re/6.5)^2)`,
    the formula is `1/sqrt(fd) = 2 log10((2 ed)^(-1) / (((0.444 + 0.135 Re)/Re) beta))`.

    Source: `fluids/friction.py`, `Rao_Kumar_2007`; papers read via fluids.
    """
    return _call("rao_kumar_2007", re, ed)


def rao_kumar_2007_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using rao_kumar_2007.

    Rao-Kumar (2007) Darcy friction factor. With `beta = 1 - 0.55 exp(-0.33 ln(Re/6.5)^2)`,
    the formula is `1/sqrt(fd) = 2 log10((2 ed)^(-1) / (((0.444 + 0.135 Re)/Re) beta))`.

    Source: `fluids/friction.py`, `Rao_Kumar_2007`; papers read via fluids.
    """
    return _call("rao_kumar_2007_f32", re, ed)


def buzzelli_2008(re: float, ed: float) -> float:
    """Return the Darcy friction factor using buzzelli_2008.

    Buzzelli (2008) Darcy friction factor. `B1 = (0.774 ln(Re) - 1.41)/(1 + 1.32 sqrt(ed))`,
    `B2 = ed Re/3.7 + 2.51 B1`, and `1/sqrt(fd) = B1 - (B1 + 2 log10(B2/Re))/(1 + 2.18/B2)`.

    Source: `fluids/friction.py`, `Buzzelli_2008`; papers read via fluids.
    """
    return _call("buzzelli_2008", re, ed)


def buzzelli_2008_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using buzzelli_2008.

    Buzzelli (2008) Darcy friction factor. `B1 = (0.774 ln(Re) - 1.41)/(1 + 1.32 sqrt(ed))`,
    `B2 = ed Re/3.7 + 2.51 B1`, and `1/sqrt(fd) = B1 - (B1 + 2 log10(B2/Re))/(1 + 2.18/B2)`.

    Source: `fluids/friction.py`, `Buzzelli_2008`; papers read via fluids.
    """
    return _call("buzzelli_2008_f32", re, ed)


def avci_karagoz_2009(re: float, ed: float) -> float:
    """Return the Darcy friction factor using avci_karagoz_2009.

    Avci-Karagoz (2009) Darcy friction factor. `fd = 6.4 / (ln(Re) - ln(1 + 0.01 Re ed (1 +
    10 sqrt(ed))))^2.4`.

    Source: `fluids/friction.py`, `Avci_Karagoz_2009`; papers read via fluids.
    """
    return _call("avci_karagoz_2009", re, ed)


def avci_karagoz_2009_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using avci_karagoz_2009.

    Avci-Karagoz (2009) Darcy friction factor. `fd = 6.4 / (ln(Re) - ln(1 + 0.01 Re ed (1 +
    10 sqrt(ed))))^2.4`.

    Source: `fluids/friction.py`, `Avci_Karagoz_2009`; papers read via fluids.
    """
    return _call("avci_karagoz_2009_f32", re, ed)


def papaevangelo_2010(re: float, ed: float) -> float:
    """Return the Darcy friction factor using papaevangelo_2010.

    Calculates the Darcy friction factor with Papaevangelo (2010). With `q = 7 - log10(re)`
    and `a = log10(ed/3.615 + 7.366/re^0.9142)`, the formula is `f_D = (0.2479 -
    0.000_094_7*q^4)/a^2`.

    Source: `fluids/friction.py`, function `Papaevangelo_2010`; papers read via fluids.
    """
    return _call("papaevangelo_2010", re, ed)


def papaevangelo_2010_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using papaevangelo_2010.

    Calculates the Darcy friction factor with Papaevangelo (2010). With `q = 7 - log10(re)`
    and `a = log10(ed/3.615 + 7.366/re^0.9142)`, the formula is `f_D = (0.2479 -
    0.000_094_7*q^4)/a^2`.

    Source: `fluids/friction.py`, function `Papaevangelo_2010`; papers read via fluids.
    """
    return _call("papaevangelo_2010_f32", re, ed)


def brkic_2011_1(re: float, ed: float) -> float:
    """Return the Darcy friction factor using brkic_2011_1.

    Calculates the Darcy friction factor with the first Brkic (2011) formula. With `beta =
    ln(re / (1.816 ln(1.1 re / ln(1 + 1.1 re))))`, the formula is `f_D = [-2
    log10(10^(-0.4343 beta) + ed/3.71)]^(-2)`.

    Source: `fluids/friction.py`, function `Brkic_2011_1`; papers read via fluids.
    """
    return _call("brkic_2011_1", re, ed)


def brkic_2011_1_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using brkic_2011_1.

    Calculates the Darcy friction factor with the first Brkic (2011) formula. With `beta =
    ln(re / (1.816 ln(1.1 re / ln(1 + 1.1 re))))`, the formula is `f_D = [-2
    log10(10^(-0.4343 beta) + ed/3.71)]^(-2)`.

    Source: `fluids/friction.py`, function `Brkic_2011_1`; papers read via fluids.
    """
    return _call("brkic_2011_1_f32", re, ed)


def brkic_2011_2(re: float, ed: float) -> float:
    """Return the Darcy friction factor using brkic_2011_2.

    Calculates the Darcy friction factor with the second Brkic (2011) formula. With `beta =
    ln(re / (1.816 ln(1.1 re / ln(1 + 1.1 re))))`, the formula is `f_D = [-2 log10(2.18
    beta/re + ed/3.71)]^(-2)`.

    Source: `fluids/friction.py`, function `Brkic_2011_2`; papers read via fluids.
    """
    return _call("brkic_2011_2", re, ed)


def brkic_2011_2_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using brkic_2011_2.

    Calculates the Darcy friction factor with the second Brkic (2011) formula. With `beta =
    ln(re / (1.816 ln(1.1 re / ln(1 + 1.1 re))))`, the formula is `f_D = [-2 log10(2.18
    beta/re + ed/3.71)]^(-2)`.

    Source: `fluids/friction.py`, function `Brkic_2011_2`; papers read via fluids.
    """
    return _call("brkic_2011_2_f32", re, ed)


def fang_2011(re: float, ed: float) -> float:
    """Return the Darcy friction factor using fang_2011.

    Calculates the Darcy friction factor with Fang (2011). The formula is `f_D = 1.613 /
    ln(a)^2`, where `a = 0.234 ed^1.1007 - 60.525/re^1.1105 + 56.291/re^1.0712`.

    Source: `fluids/friction.py`, function `Fang_2011`; papers read via fluids.
    """
    return _call("fang_2011", re, ed)


def fang_2011_f32(re: float, ed: float) -> float:
    """Return the Darcy friction factor using fang_2011.

    Calculates the Darcy friction factor with Fang (2011). The formula is `f_D = 1.613 /
    ln(a)^2`, where `a = 0.234 ed^1.1007 - 60.525/re^1.1105 + 56.291/re^1.0712`.

    Source: `fluids/friction.py`, function `Fang_2011`; papers read via fluids.
    """
    return _call("fang_2011_f32", re, ed)


def darcy_weisbach(fd: float, l: float, d: float, rho: float, v: float) -> float:
    """Return pressure drop in Pa: fd * l / d * (rho * v^2 / 2).

    fd is dimensionless; l and d are in m, rho in kg/m^3, v in m/s.
    Source: docs/c-api.md; fluids/friction.py, one_phase_dP.
    """
    return _call("darcy_weisbach", fd, l, d, rho, v)


def darcy_weisbach_f32(fd: float, l: float, d: float, rho: float, v: float) -> float:
    """Return pressure drop in Pa: fd * l / d * (rho * v^2 / 2).

    fd is dimensionless; l and d are in m, rho in kg/m^3, v in m/s.
    Source: docs/c-api.md; fluids/friction.py, one_phase_dP.
    """
    return _call("darcy_weisbach_f32", fd, l, d, rho, v)


def one_phase_dp(m: float, rho: float, mu: float, d: float, roughness: float, l: float) -> float:
    """Return single-phase pressure drop in Pa using the default friction factor.

    m is in kg/s, rho in kg/m^3, mu in Pa s; d, roughness and l are in m.
    Source: docs/c-api.md; fluids/friction.py, one_phase_dP.
    """
    return _call("one_phase_dp", m, rho, mu, d, roughness, l)


def one_phase_dp_f32(
    m: float,
    rho: float,
    mu: float,
    d: float,
    roughness: float,
    l: float,
) -> float:
    """Return single-phase pressure drop in Pa using the default friction factor.

    m is in kg/s, rho in kg/m^3, mu in Pa s; d, roughness and l are in m.
    Source: docs/c-api.md; fluids/friction.py, one_phase_dP.
    """
    return _call("one_phase_dp_f32", m, rho, mu, d, roughness, l)
