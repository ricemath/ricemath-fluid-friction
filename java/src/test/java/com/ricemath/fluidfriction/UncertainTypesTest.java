package com.ricemath.fluidfriction;

import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;
import java.util.logging.Logger;

/** Tests Measured, the uncertainty result and the shared handling. No native library is needed. */
public final class UncertainTypesTest {
    private UncertainTypesTest() {
    }

    private static FluidFrictionException expect(Runnable r) {
        try {
            r.run();
        } catch (FluidFrictionException e) {
            return e;
        }
        throw new AssertionError("no exception");
    }

    /**
     * Runs the tests.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        // Valid measured inputs
        Measured m = new Measured(2.5, 0.0);
        Check.that(m.value() == 2.5 && m.stdDev() == 0.0, "zero std");
        Measured n = new Measured(-1.0, 3.0);
        Check.that(n.value() == -1.0 && n.stdDev() == 3.0, "positive std");
        Measured x = Measured.exact(7.0);
        Check.that(x.value() == 7.0 && x.stdDev() == 0.0, "exact");

        // Invalid standard deviations
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN, Double.NEGATIVE_INFINITY}) {
            FluidFrictionException e = expect(() -> new Measured(1.0, bad));
            Check.that(e.kind() == ErrorKind.BAD_STD_DEV && "std_dev".equals(e.detail())
                    && e.getMessage().contains("std_dev"), "bad std " + bad);
        }

        // Available result accessors
        String[] names = {"re", "ed"};
        UncertainResult ok = Uncertainty.result("f", 0.02, 0.001, 0, new double[] {1.5, -2.5}, names, null);
        Check.that(ok.isAvailable() && ok.value() == 0.02 && ok.stdDev() == 0.001, "accessors");
        Check.that(ok.gradient().length == 2 && ok.gradient()[0] == 1.5 && ok.gradient()[1] == -2.5, "gradient");
        Check.that(ok.warnings().isEmpty(), "no warnings");

        // Unavailable output
        UncertainResult gone = Uncertainty.result("f", Double.NaN, Double.NaN, 2, null, names, "no derivative");
        Check.that(!gone.isAvailable(), "not available");
        FluidFrictionException u = expect(gone::value);
        Check.that(u.kind() == ErrorKind.UNAVAILABLE && u.getMessage().contains("f")
                && u.getMessage().contains("no derivative"), "unavailable error");
        Check.that(expect(gone::stdDev).kind() == ErrorKind.UNAVAILABLE, "std unavailable");
        Check.that(expect(gone::gradient).kind() == ErrorKind.UNAVAILABLE, "gradient unavailable");

        // Native statuses
        FluidFrictionException s = Uncertainty.error(7 + 256 * 2, "std_dev");
        Check.that(s.kind() == ErrorKind.BAD_STD_DEV && s.inputIndex() == 1 && "std_dev".equals(s.detail()), "status 7");
        Check.that(Uncertainty.error(8, "correlation").kind() == ErrorKind.BAD_CORRELATION, "status 8");
        Check.that(Uncertainty.error(9, "r").kind() == ErrorKind.UNAVAILABLE, "status 9");

        // Warning visibility: exactly one WARNING log
        Logger logger = Logger.getLogger("com.ricemath.fluidfriction");
        List<LogRecord> seen = new ArrayList<>();
        Handler h = new Handler() {
            @Override
            public void publish(LogRecord record) {
                seen.add(record);
            }

            @Override
            public void flush() {
            }

            @Override
            public void close() {
            }
        };
        logger.addHandler(h);
        UncertainResult w = Uncertainty.result("f", 0.02, 0.001, 1 + 256 * 2, new double[] {1.0, 2.0}, names, null);
        logger.removeHandler(h);
        Check.that(seen.size() == 1 && seen.get(0).getLevel() == Level.WARNING, "one warning log: " + seen.size());
        Check.that(w.warnings().size() == 1 && w.warnings().get(0).kind().equals("near_limit")
                && w.warnings().get(0).input().equals("ed"), "warnings()");
        Check.that(w.toString().contains("near_limit") && w.toString().contains("ed"), "toString " + w);
    }
}
