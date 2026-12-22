package com.ricemath.fluidfriction;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Replays the friction and pressure tables of the repository (tests/fixtures) through the Java methods. */
public final class ReplayTest {
    private static final double EPS64 = Math.scalb(1.0, -52);
    private static final double EPS32 = Math.scalb(1.0, -23);

    private ReplayTest() {
    }

    private static Path dir() {
        return Path.of(System.getProperty("ricemath.fixtures", "tests/fixtures"));
    }

    private static List<String[]> rows(String file) throws Exception {
        return Files.readAllLines(dir().resolve(file)).stream()
            .filter(l -> !l.startsWith("#") && !l.isBlank()).skip(1)
            .map(l -> l.split("\t", -1)).toList();
    }

    private static Method find(String name, Class<?> type, int arity) {
        for (Method m : FluidFriction.class.getMethods()) {
            if (m.getName().equals(name) && m.getParameterCount() == arity
                && m.getParameterTypes()[0] == type) {
                return m;
            }
        }
        throw new AssertionError("no Java method " + name);
    }

    private static Double invoke(Method m, double... args) throws Exception {
        Object[] a = new Object[args.length];
        for (int i = 0; i < args.length; i++) {
            a[i] = m.getParameterTypes()[0] == float.class ? (Object) (float) args[i] : (Object) args[i];
        }
        try {
            Object r = m.invoke(null, a);
            return ((Number) r).doubleValue();
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof FluidFrictionException x) {
                if (x.kind() != ErrorKind.NO_VALUE) {
                    throw new AssertionError(m.getName() + " " + x.getMessage());
                }
                return null;
            }
            throw e;
        }
    }

    private static int friction(String file, Class<?> type, double eps) throws Exception {
        int n = 0;
        for (String[] r : rows(file)) {
            String name = Check.camel(r[0]);
            boolean hasRe = !r[1].equals("-");
            boolean hasEd = !r[2].equals("-");
            int arity = (hasRe ? 1 : 0) + (hasEd ? 1 : 0);
            Method m = find(name, type, arity);
            double[] in = hasRe && hasEd ? new double[] {d(r[1]), d(r[2])}
                : new double[] {d(hasRe ? r[1] : r[2])};
            Double y = invoke(m, in);
            String at = file + " " + r[0] + " re=" + r[1] + " ed=" + r[2];
            if (r[4].equals("-")) {
                Check.that(y == null, at + ": expected an error, got " + y);
            } else {
                double o = d(r[4]);
                double k = d(r[7]);
                Check.that(y != null, at + ": unexpected NO_VALUE");
                Check.that(Math.abs(y - o) <= k * eps * Math.abs(o), at + ": " + y + " is far from " + o);
                if (!r[6].equals("-")) {
                    double x = d(r[6]);
                    Check.that(Math.abs(y - x) <= k * eps * Math.abs(x) + Math.abs(x - o), at + ": route X " + y);
                }
            }
            n++;
        }
        return n;
    }

    private static double d(String s) {
        return Double.parseDouble(s);
    }

    private static int pressure(String file, boolean f32) throws Exception {
        double eps = f32 ? EPS32 : EPS64;
        int n = 0;
        for (String[] r : rows(file)) {
            double dp = d(r[9]);
            double x = d(r[11]);
            double k = d(r[12]);
            double a = f32
                ? FluidFriction.onePhaseDp((float) d(r[0]), (float) d(r[1]), (float) d(r[2]), (float) d(r[3]), (float) d(r[4]), (float) d(r[5]))
                : FluidFriction.onePhaseDp(d(r[0]), d(r[1]), d(r[2]), d(r[3]), d(r[4]), d(r[5]));
            double b = f32
                ? FluidFriction.darcyWeisbach((float) d(r[8]), (float) d(r[5]), (float) d(r[3]), (float) d(r[1]), (float) d(r[6]))
                : FluidFriction.darcyWeisbach(d(r[8]), d(r[5]), d(r[3]), d(r[1]), d(r[6]));
            for (double y : new double[] {a, b}) {
                Check.that(Math.abs(y - dp) <= k * eps * Math.abs(dp) + 0.0, file + " row " + n + ": " + y + " vs " + dp);
                Check.that(Math.abs(y - x) <= k * eps * Math.abs(x) + Math.abs(x - dp), file + " row " + n + " X: " + y);
            }
            n++;
        }
        return n;
    }

    /**
     * Runs the replay.
     *
     * @param args not used
     * @throws Exception when a row fails
     */
    public static void main(String[] args) throws Exception {
        int a = friction("friction.tsv", double.class, EPS64);
        int b = friction("friction_f32.tsv", float.class, EPS32);
        int c = pressure("pressure.tsv", false);
        int e = pressure("pressure_f32.tsv", true);
        Check.that(a > 4000 && b > 4000 && c > 100 && e > 100, "too few rows");
        System.out.println("ReplayTest ok: " + a + " " + b + " " + c + " " + e + " rows");
    }
}
