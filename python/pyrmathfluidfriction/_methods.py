# Copyright (c) 2026 Kevin J. Rice
"""Stable native method identifiers, shared by the ctypes layer and the pyo3 module."""

from enum import IntEnum


class Method(IntEnum):
    """The friction method identifiers; the value is the native method number."""

    LAMINAR = 0
    COLEBROOK = 1
    CLAMOND = 2
    BLASIUS = 3
    PRANDTL_VON_KARMAN_NIKURADSE = 4
    VON_KARMAN = 5
    MOODY = 6
    ALSHUL_1952 = 7
    WOOD_1966 = 8
    CHURCHILL_1973 = 9
    ECK_1973 = 10
    JAIN_1976 = 11
    SWAMEE_JAIN_1976 = 12
    CHURCHILL_1977 = 13
    CHEN_1979 = 14
    ROUND_1980 = 15
    SHACHAM_1980 = 16
    BARR_1981 = 17
    ZIGRANG_SYLVESTER_1 = 18
    ZIGRANG_SYLVESTER_2 = 19
    HAALAND = 20
    SERGHIDES_1 = 21
    SERGHIDES_2 = 22
    TSAL_1989 = 23
    MANADILLI_1997 = 24
    ROMEO_2002 = 25
    SONNAD_GOUDAR_2006 = 26
    RAO_KUMAR_2007 = 27
    BUZZELLI_2008 = 28
    AVCI_KARAGOZ_2009 = 29
    PAPAEVANGELO_2010 = 30
    BRKIC_2011_1 = 31
    BRKIC_2011_2 = 32
    FANG_2011 = 33
