# Copyright (c) 2026 Kevin J. Rice
"""Darcy friction factors from the compiled pyo3 module, or over the C library with ctypes.

The wheel holds the pyo3 module `pyrmathfluidfriction._native_pyo3`; this package imports it when
it is present. Without it (a source checkout with a self-built C library), the ctypes layer
supplies the same names, signatures, error classes and messages.
"""

from pkgutil import extend_path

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
from ._whole_task import pipe_pressure_drop as pipe_pressure_drop
from ._whole_task import pipe_pressure_drop_f32 as pipe_pressure_drop_f32

# A pyo3 build of python/pyo3 alone holds only pyrmathfluidfriction/_native_pyo3: search it too.
__path__ = extend_path(__path__, __name__)

try:
    from . import _native_pyo3 as _impl  # pyright: ignore[reportMissingModuleSource]
except ImportError:
    from . import _functions as _impl
    from ._native import LIB as _LIB

    __version__: str = _LIB.rm_friction_version().decode()
    _BACKEND: str = "ctypes"
else:
    __version__ = _impl.__version__
    _BACKEND = "pyo3"

rectangular_laminar_product = _impl.rectangular_laminar_product
rectangular_laminar_product_f32 = _impl.rectangular_laminar_product_f32
annular_laminar_product = _impl.annular_laminar_product
annular_laminar_product_f32 = _impl.annular_laminar_product_f32
rectangular_hydraulic_diameter = _impl.rectangular_hydraulic_diameter
rectangular_hydraulic_diameter_f32 = _impl.rectangular_hydraulic_diameter_f32
annular_hydraulic_diameter = _impl.annular_hydraulic_diameter
annular_hydraulic_diameter_f32 = _impl.annular_hydraulic_diameter_f32
LAMINAR_TRANSITION_PIPE: float = _impl.LAMINAR_TRANSITION_PIPE
alshul_1952 = _impl.alshul_1952
alshul_1952_f32 = _impl.alshul_1952_f32
avci_karagoz_2009 = _impl.avci_karagoz_2009
avci_karagoz_2009_f32 = _impl.avci_karagoz_2009_f32
barr_1981 = _impl.barr_1981
barr_1981_f32 = _impl.barr_1981_f32
blasius = _impl.blasius
blasius_f32 = _impl.blasius_f32
brkic_2011_1 = _impl.brkic_2011_1
brkic_2011_1_f32 = _impl.brkic_2011_1_f32
brkic_2011_2 = _impl.brkic_2011_2
brkic_2011_2_f32 = _impl.brkic_2011_2_f32
buzzelli_2008 = _impl.buzzelli_2008
buzzelli_2008_f32 = _impl.buzzelli_2008_f32
chen_1979 = _impl.chen_1979
chen_1979_f32 = _impl.chen_1979_f32
churchill_1973 = _impl.churchill_1973
churchill_1973_f32 = _impl.churchill_1973_f32
churchill_1977 = _impl.churchill_1977
churchill_1977_f32 = _impl.churchill_1977_f32
clamond = _impl.clamond
clamond_f32 = _impl.clamond_f32
colebrook = _impl.colebrook
colebrook_f32 = _impl.colebrook_f32
darcy_weisbach = _impl.darcy_weisbach
darcy_weisbach_f32 = _impl.darcy_weisbach_f32
eck_1973 = _impl.eck_1973
eck_1973_f32 = _impl.eck_1973_f32
fang_2011 = _impl.fang_2011
fang_2011_f32 = _impl.fang_2011_f32
friction_factor = _impl.friction_factor
friction_factor_f32 = _impl.friction_factor_f32
friction_factor_with = _impl.friction_factor_with
friction_factor_with_f32 = _impl.friction_factor_with_f32
haaland = _impl.haaland
haaland_f32 = _impl.haaland_f32
jain_1976 = _impl.jain_1976
jain_1976_f32 = _impl.jain_1976_f32
laminar = _impl.laminar
laminar_f32 = _impl.laminar_f32
manadilli_1997 = _impl.manadilli_1997
manadilli_1997_f32 = _impl.manadilli_1997_f32
moody = _impl.moody
moody_f32 = _impl.moody_f32
one_phase_dp = _impl.one_phase_dp
one_phase_dp_f32 = _impl.one_phase_dp_f32
papaevangelo_2010 = _impl.papaevangelo_2010
papaevangelo_2010_f32 = _impl.papaevangelo_2010_f32
prandtl_von_karman_nikuradse = _impl.prandtl_von_karman_nikuradse
prandtl_von_karman_nikuradse_f32 = _impl.prandtl_von_karman_nikuradse_f32
rao_kumar_2007 = _impl.rao_kumar_2007
rao_kumar_2007_f32 = _impl.rao_kumar_2007_f32
romeo_2002 = _impl.romeo_2002
romeo_2002_f32 = _impl.romeo_2002_f32
round_1980 = _impl.round_1980
round_1980_f32 = _impl.round_1980_f32
serghides_1 = _impl.serghides_1
serghides_1_f32 = _impl.serghides_1_f32
serghides_2 = _impl.serghides_2
serghides_2_f32 = _impl.serghides_2_f32
shacham_1980 = _impl.shacham_1980
shacham_1980_f32 = _impl.shacham_1980_f32
sonnad_goudar_2006 = _impl.sonnad_goudar_2006
sonnad_goudar_2006_f32 = _impl.sonnad_goudar_2006_f32
swamee_jain_1976 = _impl.swamee_jain_1976
swamee_jain_1976_f32 = _impl.swamee_jain_1976_f32
tsal_1989 = _impl.tsal_1989
tsal_1989_f32 = _impl.tsal_1989_f32
von_karman = _impl.von_karman
von_karman_f32 = _impl.von_karman_f32
wood_1966 = _impl.wood_1966
wood_1966_f32 = _impl.wood_1966_f32
zigrang_sylvester_1 = _impl.zigrang_sylvester_1
zigrang_sylvester_1_f32 = _impl.zigrang_sylvester_1_f32
zigrang_sylvester_2 = _impl.zigrang_sylvester_2
zigrang_sylvester_2_f32 = _impl.zigrang_sylvester_2_f32
__all__ = [
    "LAMINAR_TRANSITION_PIPE",
    "BadCorrelationError",
    "BadStdDevError",
    "FrictionError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "Method",
    "NearLimitWarning",
    "NoValueError",
    "PipePressureDrop",
    "UnavailableError",
    "UnknownMethodError",
    "__version__",
    "alshul_1952",
    "alshul_1952_f32",
    "annular_hydraulic_diameter",
    "annular_hydraulic_diameter_f32",
    "annular_laminar_product",
    "annular_laminar_product_f32",
    "avci_karagoz_2009",
    "avci_karagoz_2009_f32",
    "barr_1981",
    "barr_1981_f32",
    "blasius",
    "blasius_f32",
    "brkic_2011_1",
    "brkic_2011_1_f32",
    "brkic_2011_2",
    "brkic_2011_2_f32",
    "buzzelli_2008",
    "buzzelli_2008_f32",
    "chen_1979",
    "chen_1979_f32",
    "churchill_1973",
    "churchill_1973_f32",
    "churchill_1977",
    "churchill_1977_f32",
    "clamond",
    "clamond_f32",
    "colebrook",
    "colebrook_f32",
    "darcy_weisbach",
    "darcy_weisbach_f32",
    "eck_1973",
    "eck_1973_f32",
    "fang_2011",
    "fang_2011_f32",
    "friction_factor",
    "friction_factor_f32",
    "friction_factor_with",
    "friction_factor_with_f32",
    "haaland",
    "haaland_f32",
    "jain_1976",
    "jain_1976_f32",
    "laminar",
    "laminar_f32",
    "manadilli_1997",
    "manadilli_1997_f32",
    "moody",
    "moody_f32",
    "one_phase_dp",
    "one_phase_dp_f32",
    "papaevangelo_2010",
    "papaevangelo_2010_f32",
    "pipe_pressure_drop",
    "pipe_pressure_drop_f32",
    "prandtl_von_karman_nikuradse",
    "prandtl_von_karman_nikuradse_f32",
    "rao_kumar_2007",
    "rao_kumar_2007_f32",
    "rectangular_hydraulic_diameter",
    "rectangular_hydraulic_diameter_f32",
    "rectangular_laminar_product",
    "rectangular_laminar_product_f32",
    "romeo_2002",
    "romeo_2002_f32",
    "round_1980",
    "round_1980_f32",
    "serghides_1",
    "serghides_1_f32",
    "serghides_2",
    "serghides_2_f32",
    "shacham_1980",
    "shacham_1980_f32",
    "sonnad_goudar_2006",
    "sonnad_goudar_2006_f32",
    "swamee_jain_1976",
    "swamee_jain_1976_f32",
    "tsal_1989",
    "tsal_1989_f32",
    "von_karman",
    "von_karman_f32",
    "wood_1966",
    "wood_1966_f32",
    "zigrang_sylvester_1",
    "zigrang_sylvester_1_f32",
    "zigrang_sylvester_2",
    "zigrang_sylvester_2_f32",
]

# Keep the selected compiled backend behind the type-dispatching public names.
from ._number_forms import _install

_install(globals())
