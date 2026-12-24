package com.ricemath.fluidfriction;

import java.util.ArrayList;
import java.util.List;

/** Shared handling of native errors, unavailable outputs and near_limit warnings. */
final class Uncertainty {
    private static final System.Logger LOG = System.getLogger("com.ricemath.fluidfriction");
    /** Note kind: an input is near a limit. */
    static final int NOTE_NEAR_LIMIT = 1;
    /** Note kind: the output is unavailable. */
    static final int NOTE_UNAVAILABLE = 2;

    private Uncertainty() {
    }

    /**
     * Makes the exception for a status of an uncertainty call. The input is encoded as kind + 256 * (k + 1).
     *
     * @param status the status, not zero
     * @param detail the static text of the library, or null
     * @return the exception
     */
    static FluidFrictionException error(int status, String detail) {
        int kind = status & 255;
        int input = (status >> 8) - 1;
        return switch (kind) {
            case 7 -> new FluidFrictionException(ErrorKind.BAD_STD_DEV, input, "bad_std_dev", detail);
            case 8 -> new FluidFrictionException(ErrorKind.BAD_CORRELATION, input, "bad_correlation", detail);
            case 9 -> new FluidFrictionException(ErrorKind.UNAVAILABLE, input, "unavailable", detail);
            default -> NativeLib.error(status);
        };
    }

    /**
     * Makes the result of a call that returned status 0. Logs one WARNING when there are warnings.
     *
     * @param output the output name
     * @param value the nominal value
     * @param stdDev the standard deviation
     * @param note the note: 0, or kind + 256 * (input position + 1)
     * @param gradient the partial derivatives, or null
     * @param inputs the input names in order
     * @param reason the native reason text, used when the note says unavailable
     * @return the result
     */
    static UncertainResult result(String output, double value, double stdDev, int note, double[] gradient,
            String[] inputs, String reason) {
        List<UncertainResult.Warning> warnings = new ArrayList<>();
        boolean unavailable = false;
        int kind = note & 255;
        int position = (note >> 8) - 1;
        String input = position >= 0 && position < inputs.length ? inputs[position] : "";
        if (kind == NOTE_NEAR_LIMIT) {
            warnings.add(new UncertainResult.Warning("near_limit", input));
        } else if (kind == NOTE_UNAVAILABLE) {
            unavailable = true;
        }
        UncertainResult r = new UncertainResult(value, stdDev, gradient, warnings, output,
                unavailable ? (reason == null ? "unavailable" : reason) : null);
        if (!warnings.isEmpty()) {
            LOG.log(System.Logger.Level.WARNING, "{0}: {1}", output, warnings);
        }
        return r;
    }
}
