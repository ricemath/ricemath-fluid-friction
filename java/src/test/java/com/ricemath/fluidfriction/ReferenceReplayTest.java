package com.ricemath.fluidfriction;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;

/** Replays tests/data/uncertain_reference.tsv through the measured overloads and the Propagate methods. */
public final class ReferenceReplayTest {
    private ReferenceReplayTest() {
    }

    private static boolean close(double a, double b, double rel) {
        return Math.abs(a - b) <= rel * Math.abs(b) + 1e-30;
    }

    private static Object call(Method m, Object... args) throws ReflectiveOperationException {
        try {
            return m.invoke(null, args);
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException r) {
                throw r;
            }
            throw e;
        }
    }

    private static Method find(String name, Class<?>... types) {
        try {
            return FluidFriction.class.getMethod(name, types);
        } catch (NoSuchMethodException e) {
            return null;
        }
    }

    /** Plain calls with literals compile with no cast and keep the primitive return types. */
    private static void plainCalls() {
        double d = FluidFriction.colebrook(1.0e5, 1.0e-4);
        float f = FluidFriction.colebrook(1.0e5f, 1.0e-4f);
        Check.that(Double.doubleToRawLongBits(d) == Double.doubleToRawLongBits(
            FluidFriction.colebrook(new Measured(1.0e5, 0.0), new Measured(1.0e-4, 0.0)).value()), "double bits");
        Check.that(Float.floatToRawIntBits(f) == Float.floatToRawIntBits(FluidFriction.colebrook(1.0e5f, 1.0e-4f)),
            "float bits");
        Check.that(FluidFriction.laminar(1000.0) == 0.064, "laminar");
    }

    /**
     * Runs the replay.
     *
     * @param args not used
     * @throws Exception when a row fails
     */
    public static void main(String[] args) throws Exception {
        plainCalls();
        Path file = Path.of(System.getProperty("ricemath.data", "tests/data"), "uncertain_reference.tsv");
        int replayed = 0;
        for (String line : Files.readAllLines(file)) {
            if (line.startsWith("#") || line.isBlank() || line.startsWith("function\t")) {
                continue;
            }
            String[] f = line.split("\t", -1);
            String name = Check.camel(f[0]);
            boolean one = f[1].equals("-") || f[2].equals("-");
            double[] x = one ? new double[] {Double.parseDouble(f[1].equals("-") ? f[2] : f[1])}
                : new double[] {Double.parseDouble(f[1]), Double.parseDouble(f[2])};
            Class<?>[] mt = new Class<?>[x.length];
            java.util.Arrays.fill(mt, Measured.class);
            Method over = find(name, mt);
            Class<?>[] dt = new Class<?>[x.length];
            java.util.Arrays.fill(dt, double.class);
            Method plain = find(name, dt);
            Method prop = find(name + "Propagate", double[].class, double[].class, double[][].class);
            if (over == null || plain == null || prop == null) {
                continue;
            }
            Object[] ms = new Object[x.length];
            Object[] ds = new Object[x.length];
            for (int i = 0; i < x.length; i++) {
                ms[i] = Measured.exact(x[i]);
                ds[i] = x[i];
            }
            UncertainResult a = (UncertainResult) call(over, ms);
            UncertainResult b = (UncertainResult) call(prop, x, new double[x.length], null);
            double nominal = (Double) call(plain, ds);
            double want = Double.parseDouble(f[3]);
            String at = line;
            for (UncertainResult r : new UncertainResult[] {a, b}) {
                Check.that(close(r.value(), want, 1e-9), at + ": value " + r.value());
                Check.that(r.stdDev() == 0.0, at + ": stdDev");
                Check.that(Double.doubleToRawLongBits(r.value()) == Double.doubleToRawLongBits(nominal),
                    at + ": nominal bits");
                double[] w = one ? new double[] {Double.parseDouble(f[1].equals("-") ? f[5] : f[4])}
                    : new double[] {Double.parseDouble(f[4]), Double.parseDouble(f[5])};
                Check.that(r.gradient().length == w.length, at + ": gradient length");
                for (int i = 0; i < w.length; i++) {
                    Check.that(close(r.gradient()[i], w[i], 1e-5), at + ": gradient " + i + " " + r.gradient()[i]);
                }
            }
            // a measured input gives a standard deviation from the gradient
            double[] sd = new double[x.length];
            java.util.Arrays.fill(sd, 0.0);
            sd[0] = Math.abs(x[0]) * 1e-3;
            UncertainResult s = (UncertainResult) call(prop, x, sd, null);
            Check.that(close(s.stdDev(), Math.abs(s.gradient()[0]) * sd[0], 1e-9), at + ": stdDev from gradient");
            replayed++;
        }
        Check.that(replayed >= 40, "too few rows replayed: " + replayed);
        System.out.println("ReferenceReplayTest ok: " + replayed + " rows");
    }
}
