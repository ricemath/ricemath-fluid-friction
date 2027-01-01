# Copyright (c) 2026 Kevin J. Rice
import fractions
import typing

from ._errors import BadCorrelationError as BadCorrelationError
from ._errors import BadStdDevError as BadStdDevError
from ._errors import FrictionError as FrictionError
from ._errors import InvalidInputError as InvalidInputError
from ._errors import LibraryNotFoundError as LibraryNotFoundError
from ._errors import NearLimitWarning as NearLimitWarning
from ._errors import NoValueError as NoValueError
from ._errors import UnavailableError as UnavailableError
from ._errors import UnknownMethodError as UnknownMethodError
from ._methods import Method as Method
from ._whole_task import PipePressureDrop as PipePressureDrop

_Result = typing.Any  # noqa: PYI026 (a plain alias keeps the stub name check simple)

class _Float32(typing.Protocol):
    def __float__(self) -> float: ...

class _Measured(typing.Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

def pipe_pressure_drop(
    volume_flow: float | fractions.Fraction | _Float32,
    density: float | fractions.Fraction | _Float32,
    viscosity: float | fractions.Fraction | _Float32,
    diameter: float | fractions.Fraction | _Float32,
    roughness: float | fractions.Fraction | _Float32,
    length: float | fractions.Fraction | _Float32,
    gravity: float | fractions.Fraction | _Float32,
) -> PipePressureDrop: ...
def pipe_pressure_drop_f32(
    volume_flow: float,
    density: float,
    viscosity: float,
    diameter: float,
    roughness: float,
    length: float,
    gravity: float,
) -> PipePressureDrop: ...

LAMINAR_TRANSITION_PIPE: float
__version__: str

@typing.overload
def laminar(re: float | fractions.Fraction | _Float32) -> float: ...
@typing.overload
def laminar(re: _Measured | float | fractions.Fraction | _Float32) -> _Result: ...
@typing.overload
def laminar_f32(re: float) -> float: ...
@typing.overload
def laminar_f32(re: _Measured | float) -> _Result: ...
@typing.overload
def blasius(re: float | fractions.Fraction | _Float32) -> float: ...
@typing.overload
def blasius(re: _Measured | float | fractions.Fraction | _Float32) -> _Result: ...
@typing.overload
def blasius_f32(re: float) -> float: ...
@typing.overload
def blasius_f32(re: _Measured | float) -> _Result: ...
@typing.overload
def prandtl_von_karman_nikuradse(re: float | fractions.Fraction | _Float32) -> float: ...
@typing.overload
def prandtl_von_karman_nikuradse(
    re: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def prandtl_von_karman_nikuradse_f32(re: float) -> float: ...
@typing.overload
def prandtl_von_karman_nikuradse_f32(re: _Measured | float) -> _Result: ...
@typing.overload
def von_karman(ed: float | fractions.Fraction | _Float32) -> float: ...
@typing.overload
def von_karman(ed: _Measured | float | fractions.Fraction | _Float32) -> _Result: ...
@typing.overload
def von_karman_f32(ed: float) -> float: ...
@typing.overload
def von_karman_f32(ed: _Measured | float) -> _Result: ...
@typing.overload
def colebrook(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def colebrook(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def colebrook_f32(re: float, ed: float) -> float: ...
@typing.overload
def colebrook_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def clamond(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def clamond(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def clamond_f32(re: float, ed: float) -> float: ...
@typing.overload
def clamond_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def friction_factor(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def friction_factor(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def friction_factor_f32(re: float, ed: float) -> float: ...
@typing.overload
def friction_factor_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def friction_factor_with(
    method: Method | int,
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def friction_factor_with(
    method: Method | int,
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def friction_factor_with_f32(method: Method | int, re: float, ed: float) -> float: ...
@typing.overload
def friction_factor_with_f32(
    method: Method | int,
    re: _Measured | float,
    ed: _Measured | float,
) -> _Result: ...
@typing.overload
def moody(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def moody(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def moody_f32(re: float, ed: float) -> float: ...
@typing.overload
def moody_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def alshul_1952(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def alshul_1952(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def alshul_1952_f32(re: float, ed: float) -> float: ...
@typing.overload
def alshul_1952_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def wood_1966(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def wood_1966(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def wood_1966_f32(re: float, ed: float) -> float: ...
@typing.overload
def wood_1966_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def churchill_1973(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def churchill_1973(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def churchill_1973_f32(re: float, ed: float) -> float: ...
@typing.overload
def churchill_1973_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def eck_1973(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def eck_1973(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def eck_1973_f32(re: float, ed: float) -> float: ...
@typing.overload
def eck_1973_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def jain_1976(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def jain_1976(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def jain_1976_f32(re: float, ed: float) -> float: ...
@typing.overload
def jain_1976_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def swamee_jain_1976(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def swamee_jain_1976(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def swamee_jain_1976_f32(re: float, ed: float) -> float: ...
@typing.overload
def swamee_jain_1976_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def churchill_1977(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def churchill_1977(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def churchill_1977_f32(re: float, ed: float) -> float: ...
@typing.overload
def churchill_1977_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def chen_1979(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def chen_1979(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def chen_1979_f32(re: float, ed: float) -> float: ...
@typing.overload
def chen_1979_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def round_1980(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def round_1980(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def round_1980_f32(re: float, ed: float) -> float: ...
@typing.overload
def round_1980_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def shacham_1980(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def shacham_1980(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def shacham_1980_f32(re: float, ed: float) -> float: ...
@typing.overload
def shacham_1980_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def barr_1981(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def barr_1981(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def barr_1981_f32(re: float, ed: float) -> float: ...
@typing.overload
def barr_1981_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def zigrang_sylvester_1(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def zigrang_sylvester_1(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def zigrang_sylvester_1_f32(re: float, ed: float) -> float: ...
@typing.overload
def zigrang_sylvester_1_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def zigrang_sylvester_2(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def zigrang_sylvester_2(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def zigrang_sylvester_2_f32(re: float, ed: float) -> float: ...
@typing.overload
def zigrang_sylvester_2_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def haaland(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def haaland(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def haaland_f32(re: float, ed: float) -> float: ...
@typing.overload
def haaland_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def serghides_1(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def serghides_1(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def serghides_1_f32(re: float, ed: float) -> float: ...
@typing.overload
def serghides_1_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def serghides_2(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def serghides_2(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def serghides_2_f32(re: float, ed: float) -> float: ...
@typing.overload
def serghides_2_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def tsal_1989(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def tsal_1989(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def tsal_1989_f32(re: float, ed: float) -> float: ...
@typing.overload
def tsal_1989_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def manadilli_1997(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def manadilli_1997(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def manadilli_1997_f32(re: float, ed: float) -> float: ...
@typing.overload
def manadilli_1997_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def romeo_2002(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def romeo_2002(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def romeo_2002_f32(re: float, ed: float) -> float: ...
@typing.overload
def romeo_2002_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def sonnad_goudar_2006(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def sonnad_goudar_2006(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def sonnad_goudar_2006_f32(re: float, ed: float) -> float: ...
@typing.overload
def sonnad_goudar_2006_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def rao_kumar_2007(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def rao_kumar_2007(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def rao_kumar_2007_f32(re: float, ed: float) -> float: ...
@typing.overload
def rao_kumar_2007_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def buzzelli_2008(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def buzzelli_2008(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def buzzelli_2008_f32(re: float, ed: float) -> float: ...
@typing.overload
def buzzelli_2008_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def avci_karagoz_2009(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def avci_karagoz_2009(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def avci_karagoz_2009_f32(re: float, ed: float) -> float: ...
@typing.overload
def avci_karagoz_2009_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def papaevangelo_2010(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def papaevangelo_2010(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def papaevangelo_2010_f32(re: float, ed: float) -> float: ...
@typing.overload
def papaevangelo_2010_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def brkic_2011_1(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def brkic_2011_1(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def brkic_2011_1_f32(re: float, ed: float) -> float: ...
@typing.overload
def brkic_2011_1_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def brkic_2011_2(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def brkic_2011_2(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def brkic_2011_2_f32(re: float, ed: float) -> float: ...
@typing.overload
def brkic_2011_2_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def fang_2011(
    re: float | fractions.Fraction | _Float32,
    ed: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def fang_2011(
    re: _Measured | float | fractions.Fraction | _Float32,
    ed: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def fang_2011_f32(re: float, ed: float) -> float: ...
@typing.overload
def fang_2011_f32(re: _Measured | float, ed: _Measured | float) -> _Result: ...
@typing.overload
def darcy_weisbach(
    fd: float | fractions.Fraction | _Float32,
    l: float | fractions.Fraction | _Float32,
    d: float | fractions.Fraction | _Float32,
    rho: float | fractions.Fraction | _Float32,
    v: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def darcy_weisbach(
    fd: _Measured | float | fractions.Fraction | _Float32,
    l: _Measured | float | fractions.Fraction | _Float32,
    d: _Measured | float | fractions.Fraction | _Float32,
    rho: _Measured | float | fractions.Fraction | _Float32,
    v: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def darcy_weisbach_f32(fd: float, l: float, d: float, rho: float, v: float) -> float: ...
@typing.overload
def darcy_weisbach_f32(
    fd: _Measured | float,
    l: _Measured | float,
    d: _Measured | float,
    rho: _Measured | float,
    v: _Measured | float,
) -> _Result: ...
@typing.overload
def one_phase_dp(
    m: float | fractions.Fraction | _Float32,
    rho: float | fractions.Fraction | _Float32,
    mu: float | fractions.Fraction | _Float32,
    d: float | fractions.Fraction | _Float32,
    roughness: float | fractions.Fraction | _Float32,
    l: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def one_phase_dp(
    m: _Measured | float | fractions.Fraction | _Float32,
    rho: _Measured | float | fractions.Fraction | _Float32,
    mu: _Measured | float | fractions.Fraction | _Float32,
    d: _Measured | float | fractions.Fraction | _Float32,
    roughness: _Measured | float | fractions.Fraction | _Float32,
    l: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def one_phase_dp_f32(
    m: float,
    rho: float,
    mu: float,
    d: float,
    roughness: float,
    l: float,
) -> float: ...
@typing.overload
def one_phase_dp_f32(
    m: _Measured | float,
    rho: _Measured | float,
    mu: _Measured | float,
    d: _Measured | float,
    roughness: _Measured | float,
    l: _Measured | float,
) -> _Result: ...
def rectangular_laminar_product(aspect_ratio: float | fractions.Fraction | _Float32) -> float: ...
def rectangular_laminar_product_f32(aspect_ratio: float) -> float: ...
def annular_laminar_product(radius_ratio: float | fractions.Fraction | _Float32) -> float: ...
def annular_laminar_product_f32(radius_ratio: float) -> float: ...
@typing.overload
def rectangular_hydraulic_diameter(
    width: float | fractions.Fraction | _Float32,
    height: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def rectangular_hydraulic_diameter(
    width: _Measured | float | fractions.Fraction | _Float32,
    height: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def rectangular_hydraulic_diameter_f32(width: float, height: float) -> float: ...
@typing.overload
def rectangular_hydraulic_diameter_f32(
    width: _Measured | float,
    height: _Measured | float,
) -> _Result: ...
@typing.overload
def annular_hydraulic_diameter(
    inner_radius: float | fractions.Fraction | _Float32,
    outer_radius: float | fractions.Fraction | _Float32,
) -> float: ...
@typing.overload
def annular_hydraulic_diameter(
    inner_radius: _Measured | float | fractions.Fraction | _Float32,
    outer_radius: _Measured | float | fractions.Fraction | _Float32,
) -> _Result: ...
@typing.overload
def annular_hydraulic_diameter_f32(inner_radius: float, outer_radius: float) -> float: ...
@typing.overload
def annular_hydraulic_diameter_f32(
    inner_radius: _Measured | float,
    outer_radius: _Measured | float,
) -> _Result: ...
