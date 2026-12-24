package com.ricemath.fluidfriction;

import java.util.List;

/**
 * The result of a call with measured inputs. An output can be unavailable: then
 * {@link #isAvailable()} is false and every read of the value, the standard deviation or the
 * gradient throws a {@link FluidFrictionException} of kind {@link ErrorKind#UNAVAILABLE}.
 * Read the warnings; a near_limit warning names an input that is near a limit.
 *
 * @param nominal the nominal value, NaN when unavailable
 * @param deviation the standard deviation, NaN when unavailable
 * @param grad the partial derivatives in input order
 * @param warnings the warnings of the call
 * @param output the name of the output
 * @param reason the native reason when the output is unavailable, else null
 */
public record UncertainResult(double nominal, double deviation, double[] grad, List<Warning> warnings,
        String output, String reason) {
    /**
     * A warning of a call.
     *
     * @param kind the warning name, for example near_limit
     * @param input the name of the affected input, or an empty text when none is named
     */
    public record Warning(String kind, String input) {
        @Override
        public String toString() {
            return input.isEmpty() ? kind : kind + " (" + input + ")";
        }
    }

    /** Makes a result; copies the gradient and the warnings. */
    public UncertainResult {
        grad = grad == null ? new double[0] : grad.clone();
        warnings = List.copyOf(warnings);
    }

    /**
     * Tells if the output has a value.
     *
     * @return true when available
     */
    public boolean isAvailable() {
        return reason == null;
    }

    private void require() {
        if (reason != null) {
            throw new FluidFrictionException(ErrorKind.UNAVAILABLE, -1, "unavailable", output + ": " + reason);
        }
    }

    /**
     * Returns the nominal value.
     *
     * @return the value
     * @throws FluidFrictionException when the output is unavailable
     */
    public double value() {
        require();
        return nominal;
    }

    /**
     * Returns the standard deviation.
     *
     * @return the standard deviation
     * @throws FluidFrictionException when the output is unavailable
     */
    public double stdDev() {
        require();
        return deviation;
    }

    /**
     * Returns the partial derivatives in input order.
     *
     * @return a copy of the gradient
     * @throws FluidFrictionException when the output is unavailable
     */
    public double[] gradient() {
        require();
        return grad.clone();
    }

    /**
     * Returns the warnings of the call.
     *
     * @return the warnings, also when the output is unavailable
     */
    @Override
    public List<Warning> warnings() {
        return warnings;
    }

    @Override
    public String toString() {
        String text = isAvailable() ? output + "=" + nominal + " +/- " + deviation : output + " unavailable: " + reason;
        return warnings.isEmpty() ? text : text + " warnings=" + warnings;
    }
}
