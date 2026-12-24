package com.ricemath.fluidfriction;

import java.lang.reflect.Modifier;
import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;
import java.util.logging.Logger;

/** Tests the measured overloads and the Propagate methods against the native library. */
public final class PropagateTest {
    private PropagateTest() {
    }

    private static FluidFrictionException expect(Runnable r) {
        try {
            r.run();
        } catch (FluidFrictionException e) {
            return e;
        }
        throw new AssertionError("no exception");
    }

    private static void coverage() throws ReflectiveOperationException {
        int checked = 0;
        for (java.lang.reflect.Method m : FluidFriction.class.getDeclaredMethods()) {
            if (!Modifier.isPublic(m.getModifiers()) || m.getReturnType() != double.class
                || m.getParameterCount() == 0 || m.getName().endsWith("Propagate")) {
                continue;
            }
            Class<?>[] p = m.getParameterTypes();
            boolean with = p[0] == Method.class;
            int first = with ? 1 : 0;
            boolean plain = true;
            for (int i = first; i < p.length; i++) {
                plain &= p[i] == double.class;
            }
            if (!plain || m.getName().endsWith("Product")) {
                continue;
            }
            Class<?>[] measured = p.clone();
            for (int i = first; i < p.length; i++) {
                measured[i] = Measured.class;
            }
            FluidFriction.class.getMethod(m.getName(), measured);
            Class<?>[] arrays = with ? new Class<?>[] {Method.class, double[].class, double[].class, double[][].class}
                : new Class<?>[] {double[].class, double[].class, double[][].class};
            FluidFriction.class.getMethod(m.getName() + "Propagate", arrays);
            checked++;
        }
        Check.that(checked == 40, "40 methods have the overloads, found " + checked);
    }

    /**
     * Runs the tests.
     *
     * @param args not used
     * @throws ReflectiveOperationException when a method is missing
     */
    public static void main(String[] args) throws ReflectiveOperationException {
        coverage();

        // Nominal bits, gradient and variance with identity and explicit correlation
        double re = 5.0e4;
        double ed = 1.0e-3;
        UncertainResult r = FluidFriction.colebrook(new Measured(re, 500.0), new Measured(ed, 1.0e-4));
        Check.that(Double.doubleToRawLongBits(r.value()) == Double.doubleToRawLongBits(FluidFriction.colebrook(re, ed)),
            "nominal bits");
        double[] g = r.gradient();
        double var = g[0] * g[0] * 500.0 * 500.0 + g[1] * g[1] * 1.0e-8;
        Check.that(Math.abs(r.stdDev() - Math.sqrt(var)) <= 1e-12 * r.stdDev(), "identity variance");
        double[][] c = {{1.0, 0.5}, {0.5, 1.0}};
        UncertainResult rc = FluidFriction.colebrookPropagate(new double[] {re, ed}, new double[] {500.0, 1.0e-4}, c);
        double cv = var + 2 * g[0] * g[1] * 500.0 * 1.0e-4 * 0.5;
        Check.that(Math.abs(rc.stdDev() - Math.sqrt(cv)) <= 1e-12 * rc.stdDev(), "correlated variance");
        UncertainResult rf = FluidFriction.colebrookPropagate(new float[] {(float) re, (float) ed},
            new float[] {500f, 1.0e-4f}, null);
        Check.that(rf.stdDev() > 0.0 && rf.value() == FluidFriction.colebrook((float) re, (float) ed), "float form");

        // Exact inputs
        UncertainResult ex = FluidFriction.colebrook(Measured.exact(re), Measured.exact(ed));
        Check.that(ex.stdDev() == 0.0 && ex.warnings().isEmpty(), "exact");

        // Fifth form: method code first
        UncertainResult w = FluidFriction.frictionFactorWith(Method.MOODY, new Measured(re, 10.0), new Measured(ed, 1e-5));
        Check.that(w.value() == FluidFriction.frictionFactorWith(Method.MOODY, re, ed), "with nominal");

        // Interval leaves the range: near_limit through warnings, toString and one log record
        List<LogRecord> records = new ArrayList<>();
        Logger log = Logger.getLogger("com.ricemath.fluidfriction");
        Handler h = new Handler() {
            @Override
            public void publish(LogRecord record) {
                records.add(record);
            }

            @Override
            public void flush() {
            }

            @Override
            public void close() {
            }
        };
        log.addHandler(h);
        log.setLevel(Level.ALL);
        UncertainResult nl = FluidFriction.colebrook(new Measured(re, 1.0e3), new Measured(0.5e-3, 0.4e-3));
        Check.that(nl.warnings().size() == 1 && nl.warnings().get(0).kind().equals("near_limit"), "near_limit warning");
        Check.that(nl.toString().contains("near_limit"), "near_limit in toString");
        long warned = records.stream().filter(x -> x.getLevel().intValue() >= Level.WARNING.intValue()).count();
        Check.that(warned == 1, "one WARNING record, found " + warned);
        log.removeHandler(h);

        // Errors keep their context
        FluidFrictionException e = expect(() -> FluidFriction.colebrook(new Measured(-1.0, 0.1), new Measured(ed, 0.0)));
        Check.that(e.kind() == ErrorKind.INVALID_INPUT && e.inputIndex() == 0, "out of range input " + e.getMessage());
        e = expect(() -> FluidFriction.colebrookPropagate(new double[] {re, ed}, new double[] {1.0, 1.0},
            new double[][] {{1.0, 2.0}, {2.0, 1.0}}));
        Check.that(e.kind() == ErrorKind.BAD_CORRELATION, "bad correlation " + e.getMessage());
        e = expect(() -> FluidFriction.colebrookPropagate(new double[] {re}, new double[] {1.0}, null));
        Check.that(e.kind() == ErrorKind.INVALID_INPUT, "length");
        e = expect(() -> FluidFriction.colebrookPropagate(new double[] {re, ed}, new double[] {1.0, -1.0}, null));
        Check.that(e.kind() == ErrorKind.BAD_STD_DEV && e.inputIndex() == 1, "bad std " + e.getMessage());

        // A jump at Re 2040 makes the single output unavailable, with its reason and input
        e = expect(() -> FluidFriction.frictionFactor(new Measured(2030.0, 10.0), Measured.exact(0.001)));
        Check.that(e.kind() == ErrorKind.UNAVAILABLE && e.detail().contains("frictionFactor"), "jump " + e.getMessage());
        Check.that(FluidFriction.frictionFactor(Measured.exact(2040.0), Measured.exact(0.001)).stdDev() == 0.0,
            "exact inputs at a jump keep zero uncertainty");
        UncertainResult far = FluidFriction.frictionFactor(new Measured(5000.0, 10.0), Measured.exact(0.001));
        Check.that(far.gradient().length == 2 && far.warnings().isEmpty(), "far from the seam");
        System.out.println("PropagateTest passed");
    }
}
