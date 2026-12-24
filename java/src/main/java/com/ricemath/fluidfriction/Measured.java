package com.ricemath.fluidfriction;

/**
 * A measured input: a value and its standard deviation. The standard deviation must be finite and
 * not negative; zero means an exact input.
 *
 * @param value the value
 * @param stdDev the standard deviation, finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** The detail text that names the invalid field. */
    static final String BAD_FIELD = "std_dev";

    /**
     * Makes a measured input.
     *
     * @throws FluidFrictionException with kind {@link ErrorKind#BAD_STD_DEV} when stdDev is negative, infinite or NaN
     */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new FluidFrictionException(ErrorKind.BAD_STD_DEV, -1, "bad_std_dev", BAD_FIELD);
        }
    }

    /**
     * Makes an exact input, which has a standard deviation of zero.
     *
     * @param value the value
     * @return the input
     */
    public static Measured exact(double value) {
        return new Measured(value, 0.0);
    }
}
