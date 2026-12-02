# Copyright (c) 2026 Kevin J. Rice
from typing import ClassVar

VERSION: str
__version__: str
LAMINAR_TRANSITION_PIPE: float

class FrictionError(Exception):
    status: int
    code: str
    input: str | None
    reason: str

class InvalidInputError(FrictionError, ValueError): ...
class NoValueError(FrictionError, ArithmeticError): ...
class UnknownMethodError(FrictionError, ValueError): ...

class Method:
    LAMINAR: ClassVar[Method]
    COLEBROOK: ClassVar[Method]
    CLAMOND: ClassVar[Method]
    BLASIUS: ClassVar[Method]
    PRANDTL_VON_KARMAN_NIKURADSE: ClassVar[Method]
    VON_KARMAN: ClassVar[Method]
    MOODY: ClassVar[Method]
    ALSHUL_1952: ClassVar[Method]
    WOOD_1966: ClassVar[Method]
    CHURCHILL_1973: ClassVar[Method]
    ECK_1973: ClassVar[Method]
    JAIN_1976: ClassVar[Method]
    SWAMEE_JAIN_1976: ClassVar[Method]
    CHURCHILL_1977: ClassVar[Method]
    CHEN_1979: ClassVar[Method]
    ROUND_1980: ClassVar[Method]
    SHACHAM_1980: ClassVar[Method]
    BARR_1981: ClassVar[Method]
    ZIGRANG_SYLVESTER_1: ClassVar[Method]
    ZIGRANG_SYLVESTER_2: ClassVar[Method]
    HAALAND: ClassVar[Method]
    SERGHIDES_1: ClassVar[Method]
    SERGHIDES_2: ClassVar[Method]
    TSAL_1989: ClassVar[Method]
    MANADILLI_1997: ClassVar[Method]
    ROMEO_2002: ClassVar[Method]
    SONNAD_GOUDAR_2006: ClassVar[Method]
    RAO_KUMAR_2007: ClassVar[Method]
    BUZZELLI_2008: ClassVar[Method]
    AVCI_KARAGOZ_2009: ClassVar[Method]
    PAPAEVANGELO_2010: ClassVar[Method]
    BRKIC_2011_1: ClassVar[Method]
    BRKIC_2011_2: ClassVar[Method]
    FANG_2011: ClassVar[Method]
    def __int__(self) -> int: ...

def laminar(re: float) -> float: ...
def blasius(re: float) -> float: ...
def prandtl_von_karman_nikuradse(re: float) -> float: ...
def von_karman(ed: float) -> float: ...
def colebrook(re: float, ed: float) -> float: ...
def clamond(re: float, ed: float) -> float: ...
def friction_factor(re: float, ed: float) -> float: ...
def friction_factor_with(method: Method | int, re: float, ed: float) -> float: ...
def laminar_f32(re: float) -> float: ...
def blasius_f32(re: float) -> float: ...
def prandtl_von_karman_nikuradse_f32(re: float) -> float: ...
def von_karman_f32(ed: float) -> float: ...
def colebrook_f32(re: float, ed: float) -> float: ...
def clamond_f32(re: float, ed: float) -> float: ...
def friction_factor_f32(re: float, ed: float) -> float: ...
def friction_factor_with_f32(method: Method | int, re: float, ed: float) -> float: ...
