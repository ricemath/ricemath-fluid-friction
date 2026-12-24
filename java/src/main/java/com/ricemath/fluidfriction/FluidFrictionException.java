package com.ricemath.fluidfriction;

/**
 * Thrown when the C library rejects an input or has no value. It holds the error kind and the
 * position of the input that the library names. It never holds a status code of the C library.
 */
public final class FluidFrictionException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The error kind. */
    private final ErrorKind kind;
    /** The position of the invalid input. */
    private final int inputIndex;
    /** The name of the kind. */
    private final String kindName;
    /** The detail text, or null. */
    private final String detail;

    /**
     * Makes an exception.
     *
     * @param kind the error kind
     * @param inputIndex the zero-based position of the invalid input, or -1 when the library names none
     * @param kindName the text name that the C library gives to the kind, for example {@code invalid_input}
     */
    public FluidFrictionException(ErrorKind kind, int inputIndex, String kindName) {
        this(kind, inputIndex, kindName, null);
    }

    /**
     * Makes an exception that holds a detail text.
     *
     * @param kind the error kind
     * @param inputIndex the zero-based position of the invalid input, or -1 when the library names none
     * @param kindName the text name that the C library gives to the kind
     * @param detail the text that the library gives, for example {@code std_dev}, or null
     */
    public FluidFrictionException(ErrorKind kind, int inputIndex, String kindName, String detail) {
        super(kindName + (inputIndex >= 0 ? " at input " + inputIndex : "") + (detail != null ? ": " + detail : ""));
        this.kind = kind;
        this.inputIndex = inputIndex;
        this.kindName = kindName;
        this.detail = detail;
    }

    /**
     * Returns the detail text.
     *
     * @return the detail, or null when there is none
     */
    public String detail() {
        return detail;
    }

    /**
     * Returns the error kind.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Returns the zero-based position of the invalid input.
     *
     * @return the position, or -1 when the library names none
     */
    public int inputIndex() {
        return inputIndex;
    }

    /**
     * Returns the text name that the C library gives to the kind.
     *
     * @return the name
     */
    public String kindName() {
        return kindName;
    }
}
