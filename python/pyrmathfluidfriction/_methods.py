# Copyright (c) 2026 Kevin J. Rice
"""Stable native method identifiers, shared by the ctypes layer and the pyo3 module."""

from enum import IntEnum


class Method(IntEnum):
    """The friction method identifiers; the value is the native method number."""

    Method = 0
    LAMINAR = 1
    COLEBROOK = 2
    CLAMOND = 3
    BLASIUS = 4
    PRANDTL_VON_KARMAN_NIKURADSE = 5
    VON_KARMAN = 6
    MOODY = 7
    ALSHUL_1952 = 8
    WOOD_1966 = 9
    CHURCHILL_1973 = 10
    ECK_1973 = 11
    JAIN_1976 = 12
    SWAMEE_JAIN_1976 = 13
    CHURCHILL_1977 = 14
    CHEN_1979 = 15
    ROUND_1980 = 16
    SHACHAM_1980 = 17
    BARR_1981 = 18
    ZIGRANG_SYLVESTER_1 = 19
    ZIGRANG_SYLVESTER_2 = 20
    HAALAND = 21
    SERGHIDES_1 = 22
    SERGHIDES_2 = 23
    TSAL_1989 = 24
    MANADILLI_1997 = 25
    ROMEO_2002 = 26
    SONNAD_GOUDAR_2006 = 27
    RAO_KUMAR_2007 = 28
    BUZZELLI_2008 = 29
    AVCI_KARAGOZ_2009 = 30
    PAPAEVANGELO_2010 = 31
    BRKIC_2011_1 = 32
    BRKIC_2011_2 = 33
    FANG_2011 = 34
