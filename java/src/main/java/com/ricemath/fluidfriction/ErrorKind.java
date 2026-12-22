package com.ricemath.fluidfriction;

/** The kind of an error that the C library reports. */
public enum ErrorKind {
    /** An input is outside its range, or is not a finite number. */
    INVALID_INPUT,
    /** The formula gives no positive finite value. */
    NO_VALUE,
    /** A pointer that the binding gave to the library was null. */
    NULL_POINTER,
    /** The library caught an internal panic. */
    PANIC,
    /** The library reports an error that it cannot name. */
    UNKNOWN_ERROR,
    /** The method code is not known to the library. */
    UNKNOWN_METHOD,
    /** The library returned a kind that this binding does not know. */
    UNKNOWN
}
