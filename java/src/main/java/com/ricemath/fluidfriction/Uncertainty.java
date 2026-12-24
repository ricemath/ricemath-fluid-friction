package com.ricemath.fluidfriction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.util.ArrayList;
import java.util.List;

/** Shared handling of native errors, unavailable outputs and near_limit warnings. */
@SuppressWarnings("restricted")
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
            default -> {
                FluidFrictionException e = NativeLib.error(status);
                yield new FluidFrictionException(e.kind(), e.inputIndex(), e.kindName(), detail);
            }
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

    private static FluidFrictionException bad(ErrorKind kind, String name, String detail) {
        return new FluidFrictionException(kind, -1, name, detail);
    }

    private static void check(Object x, Object stdDev, int n, int sdLength, int xLength) {
        if (x == null || stdDev == null) {
            throw bad(ErrorKind.NULL_POINTER, "null_pointer", "x and std_dev");
        }
        if (xLength != n || sdLength != n) {
            throw bad(ErrorKind.INVALID_INPUT, "invalid_input", "x and std_dev need " + n + " values");
        }
    }

    private static String text(MemorySegment pointer) {
        return pointer.equals(MemorySegment.NULL) ? null : pointer.reinterpret(256).getString(0);
    }

    private static String describe(String output, String why) {
        return why == null ? output : output + ": " + why;
    }

    private static String noteText(int note) {
        try {
            return text((MemorySegment) PropagateHandles.NOTE_TEXT.invoke(note));
        } catch (Throwable t) {
            throw NativeLib.unexpected(t);
        }
    }

    private static int call(MethodHandle h, int method, MemorySegment[] s) {
        try {
            if (method >= 0) {
                return (int) h.invoke(method, s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]);
            }
            return (int) h.invoke(s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]);
        } catch (FluidFrictionException e) {
            throw e;
        } catch (Throwable t) {
            throw NativeLib.unexpected(t);
        }
    }

    /** Calls a double precision _propagate function. A negative method means the function takes none. */
    static UncertainResult propagate(MethodHandle h, int method, String output, String[] inputs, double[] x,
            double[] stdDev, double[][] correlation) {
        int n = inputs.length;
        check(x, stdDev, n, stdDev == null ? 0 : stdDev.length, x == null ? 0 : x.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment xs = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, x);
            MemorySegment sd = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, stdDev);
            MemorySegment corr = MemorySegment.NULL;
            if (correlation != null) {
                double[] flat = new double[n * n];
                if (correlation.length != n) {
                    throw bad(ErrorKind.BAD_CORRELATION, "bad_correlation", "correlation");
                }
                for (int i = 0; i < n; i++) {
                    if (correlation[i] == null || correlation[i].length != n) {
                        throw bad(ErrorKind.BAD_CORRELATION, "bad_correlation", "correlation");
                    }
                    System.arraycopy(correlation[i], 0, flat, i * n, n);
                }
                corr = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, flat);
            }
            MemorySegment value = arena.allocate(8, 8);
            MemorySegment dev = arena.allocate(8, 8);
            MemorySegment note = arena.allocate(4, 4);
            MemorySegment grad = arena.allocate(8L * n, 8);
            MemorySegment detail = arena.allocate(8, 8);
            int status = call(h, method, new MemorySegment[] {xs, sd, corr, value, dev, note, grad, detail});
            if (status != 0) {
                throw error(status, describe(output, text(detail.get(ValueLayout.ADDRESS, 0))));
            }
            double[] g = grad.toArray(ValueLayout.JAVA_DOUBLE);
            return finish(output, value.get(ValueLayout.JAVA_DOUBLE, 0), dev.get(ValueLayout.JAVA_DOUBLE, 0),
                note.get(ValueLayout.JAVA_INT, 0), g, inputs);
        }
    }

    /** Calls a single precision _propagate function. A negative method means the function takes none. */
    static UncertainResult propagate(MethodHandle h, int method, String output, String[] inputs, float[] x,
            float[] stdDev, float[][] correlation) {
        int n = inputs.length;
        check(x, stdDev, n, stdDev == null ? 0 : stdDev.length, x == null ? 0 : x.length);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment xs = arena.allocateFrom(ValueLayout.JAVA_FLOAT, x);
            MemorySegment sd = arena.allocateFrom(ValueLayout.JAVA_FLOAT, stdDev);
            MemorySegment corr = MemorySegment.NULL;
            if (correlation != null) {
                float[] flat = new float[n * n];
                if (correlation.length != n) {
                    throw bad(ErrorKind.BAD_CORRELATION, "bad_correlation", "correlation");
                }
                for (int i = 0; i < n; i++) {
                    if (correlation[i] == null || correlation[i].length != n) {
                        throw bad(ErrorKind.BAD_CORRELATION, "bad_correlation", "correlation");
                    }
                    System.arraycopy(correlation[i], 0, flat, i * n, n);
                }
                corr = arena.allocateFrom(ValueLayout.JAVA_FLOAT, flat);
            }
            MemorySegment value = arena.allocate(4, 4);
            MemorySegment dev = arena.allocate(4, 4);
            MemorySegment note = arena.allocate(4, 4);
            MemorySegment grad = arena.allocate(4L * n, 4);
            MemorySegment detail = arena.allocate(8, 8);
            int status = call(h, method, new MemorySegment[] {xs, sd, corr, value, dev, note, grad, detail});
            if (status != 0) {
                throw error(status, describe(output, text(detail.get(ValueLayout.ADDRESS, 0))));
            }
            float[] raw = grad.toArray(ValueLayout.JAVA_FLOAT);
            double[] g = new double[n];
            for (int i = 0; i < n; i++) {
                g[i] = raw[i];
            }
            return finish(output, value.get(ValueLayout.JAVA_FLOAT, 0), dev.get(ValueLayout.JAVA_FLOAT, 0),
                note.get(ValueLayout.JAVA_INT, 0), g, inputs);
        }
    }

    private static UncertainResult finish(String output, double value, double dev, int note, double[] g,
            String[] inputs) {
        if ((note & 255) == NOTE_UNAVAILABLE) {
            int position = (note >> 8) - 1;
            throw new FluidFrictionException(ErrorKind.UNAVAILABLE, position, "unavailable",
                output + ": " + noteText(note));
        }
        return result(output, value, dev, note, g, inputs, null);
    }
}
